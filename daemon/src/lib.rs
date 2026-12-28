//! LightBridge: shows on one WiZ bulb what AI coding agents are doing.
//!
//! This file holds the rules and the bulb protocol, as functions that take no hidden input.
//! `app.rs` holds everything that touches the computer: the web server, settings, sounds, Claude Code's
//! hooks and the login item.

pub mod app;

use base64::Engine;
use hmac::{Hmac, Mac};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use sha2::Sha256;
use std::collections::{BTreeMap, HashMap};
use std::net::UdpSocket;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// How long one thinking project keeps the bulb before another thinking project may take it.
pub const TURN_SECONDS: f64 = 10.0;
const BREATH_SECONDS: f64 = 4.0; // one breath of the thinking signal
pub const MAX_BODY: usize = 10 * 1024 * 1024; // hook payloads carry whole tool inputs
const GET_PILOT: &[u8] = br#"{"method":"getPilot","params":{}}"#;

/// What a getPilot answer or a setPilot command holds.
pub type Pilot = Map<String, Value>;
/// (project folder, session id)
pub type Key = (String, String);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Thinking = 1,
    Finished = 2, // above thinking: it lasts only a few seconds, and green would otherwise never show while another project works
    NeedsPermission = 3, // the number is the priority: the highest one gets the bulb
}

impl State {
    pub fn parse(name: &str) -> Option<State> {
        match name {
            "thinking" => Some(State::Thinking),
            "needs_permission" => Some(State::NeedsPermission),
            "finished" => Some(State::Finished),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            State::NeedsPermission => "needs_permission",
            State::Thinking => "thinking",
            State::Finished => "finished",
        }
    }

    fn default_color(self) -> &'static str {
        match self {
            State::NeedsPermission => "#FF3C00",
            State::Thinking => "#00D2FF",
            // pure green: with any red or blue in it the bulb shows a mint too close to the thinking cyan
            State::Finished => "#00FF00",
        }
    }
}

/// `config.json`, which the page writes.
#[derive(Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Config {
    pub bulb_ip: Option<String>,
    pub signing_key: Option<String>,
    pub bulb_mac: Option<String>,
    pub port: u16,
    pub session_ttl_seconds: f64,
    pub permission_ttl_seconds: f64,
    pub finished_hold_seconds: f64,
    pub flash_seconds: f64,
    pub colors: BTreeMap<String, String>, // {"/path/to/repo": "#RRGGBB"}, matched by path prefix
    pub sounds: BTreeMap<String, String>, // {"needs_permission": "Glass", "finished": "Hero"}; absent = silent
    /// {"/path/to/repo": {"finished": "Ping", "needs_permission": null}}: a project's own sounds; null = silent,
    /// a signal left out = the sound above. Matched by path prefix, like colors.
    pub project_sounds: BTreeMap<String, BTreeMap<String, Option<String>>>,
    pub wiz_port: u16, // only the tests change this, to stand a fake bulb on this computer
}

impl Default for Config {
    fn default() -> Self {
        Config {
            bulb_ip: None,
            signing_key: None,
            bulb_mac: None,
            port: 8765,
            session_ttl_seconds: 900.0,
            permission_ttl_seconds: 7200.0,
            finished_hold_seconds: 8.0,
            flash_seconds: 0.0, // every signal holds full brightness unless someone asks for a flashing alert
            colors: BTreeMap::new(),
            // LightBridge's own two chimes (assets/sounds); "sounds": {} in config.json is silence
            sounds: [("needs_permission", "Nudge"), ("finished", "Done")]
                .map(|(signal, name)| (signal.to_string(), name.to_string()))
                .into(),
            project_sounds: BTreeMap::new(),
            wiz_port: 38899,
        }
    }
}

impl Config {
    /// The saved settings, or the defaults when there is no file yet.
    pub fn load(file: &Path) -> Result<Config, String> {
        match std::fs::read_to_string(file) {
            Ok(text) => serde_json::from_str(&text).map_err(|problem| format!("{}: {problem}", file.display())),
            Err(problem) if problem.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
            // there but unreadable (not UTF-8, no permission): as much a damaged file as bad JSON, and as untouchable
            Err(problem) => Err(format!("{}: {problem}", file.display())),
        }
    }
}

pub fn now() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}

/// A helper agent that a session started for part of its task.
#[derive(Debug, PartialEq)]
pub struct Sub {
    pub id: String,
    pub kind: String, // what sort of helper, as the agent names it: "Explore", "general-purpose"
    pub started: f64,
    pub ended: Option<f64>,
}

/// What the dashboard shows beside a session's state. Kept in memory only, never written to disk.
#[derive(Debug, PartialEq, Default)]
pub struct Info {
    pub agent: String,
    pub tool: Option<String>,
    pub calls: u64,
    pub started: f64,
    pub task: Option<String>, // the first line of the latest prompt, cut short
    pub subs: Vec<Sub>,       // the helpers of the current task, oldest first
}

const MAX_SUBS: usize = 12; // a dashboard column, not a history

/// Every live session, and which thinking project holds the bulb at the moment.
#[derive(Default)]
pub struct Board {
    pub sessions: HashMap<Key, (State, f64)>, // -> (state, time of last event)
    pub info: HashMap<Key, Info>,
    turn: Option<(Key, f64)>, // (holder, until)
}

impl Board {
    /// Apply one event; `None` means the session ended. Returns whether the session entered a new state,
    /// so a sound plays once and not on every repeat. Only the tool's name is kept, never what it was given
    /// or returned.
    pub fn record(&mut self, mut key: Key, state: Option<State>, event: &Pilot, now: f64) -> bool {
        // A session stays with the folder it started in. Claude Code reports its current folder, which moves
        // when it runs `cd`; without this, one session would become several, and the old ones would never finish.
        if !key.1.is_empty() {
            if let Some(known) = self.sessions.keys().find(|known| known.1 == key.1) {
                key = known.clone();
            }
        }
        let Some(state) = state else {
            self.sessions.remove(&key);
            self.info.remove(&key);
            return false;
        };
        let text = |name: &str| event.get(name).and_then(Value::as_str).filter(|value| !value.is_empty());
        if let Some(sub) = text("sub") {
            // A helper starting or stopping says nothing about the session's own state. A helper left running
            // in the background can stop after the session has finished, and must not set it thinking again.
            if let Some(info) = self.info.get_mut(&key) {
                let id = text("agent_id").unwrap_or("");
                let known = info.subs.iter().position(|helper| helper.id == id && helper.ended.is_none());
                match (sub, known) {
                    ("stop", Some(at)) => info.subs[at].ended = Some(now),
                    ("start", None) => {
                        let kind = text("agent_type").unwrap_or("Sub-agent").chars().take(40).collect();
                        info.subs.push(Sub { id: id.chars().take(80).collect(), kind, started: now, ended: None });
                        if info.subs.len() > MAX_SUBS {
                            info.subs.remove(0);
                        }
                    }
                    _ => {} // a stop for a helper we never saw start, or a start told twice
                }
            }
            return false;
        }
        let changed = self.sessions.get(&key).map(|(old, _)| *old) != Some(state);
        self.sessions.insert(key.clone(), (state, now));
        let info = self.info.entry(key).or_insert_with(|| Info {
            agent: text("agent").unwrap_or("").chars().take(40).collect(),
            started: now,
            ..Info::default()
        });
        if text("hook_event_name") == Some("UserPromptSubmit") {
            // A new task: show its first line, and start its list of helpers afresh. Lines that open with "<"
            // are notes Claude Code adds for itself, such as a finished background task, not what you typed.
            info.task = text("prompt")
                .and_then(|prompt| prompt.lines().map(str::trim).find(|line| !line.is_empty() && !line.starts_with('<')))
                .map(|line| line.chars().take(80).collect());
            info.subs.clear();
        }
        if let Some(tool) = text("tool_name").or(text("tool")) {
            // while thinking: the tool that just ran; while waiting: the tool it wants to run
            info.tool = Some(tool.chars().take(60).collect());
            info.calls += (state == State::Thinking) as u64;
        }
        changed
    }

    /// Drop expired sessions, then return the (state, project, since) the bulb should show.
    pub fn aggregate(&mut self, now: f64, cfg: &Config) -> Option<(State, String, f64)> {
        self.sessions.retain(|_, (state, t)| {
            let ttl = match state {
                State::Thinking => cfg.session_ttl_seconds,
                State::NeedsPermission => cfg.permission_ttl_seconds,
                State::Finished => cfg.finished_hold_seconds,
            };
            now - *t <= ttl
        });
        let sessions = &self.sessions;
        self.info.retain(|key, _| sessions.contains_key(key)); // what a session was doing goes when it does
        let (mut key, (mut state, mut since)) = self
            .sessions
            .iter()
            .max_by(|a, b| (a.1 .0 as u8, a.1 .1).partial_cmp(&(b.1 .0 as u8, b.1 .1)).unwrap())
            .map(|(key, value)| (key.clone(), *value))?;
        if state == State::Thinking {
            // Several busy projects would otherwise swap the bulb's colour on every tool call. An alert
            // or a finish outranks thinking, so it still cuts in at once.
            let holder = self.turn.as_ref().filter(|(holder, until)| {
                *holder != key && now < *until && matches!(self.sessions.get(holder), Some((State::Thinking, _)))
            });
            if let Some((holder, _)) = holder {
                key = holder.clone();
                (state, since) = self.sessions[&key];
            } else if self.turn.as_ref().map(|(holder, _)| holder) != Some(&key) {
                self.turn = Some((key.clone(), now + TURN_SECONDS));
            }
        }
        Some((state, key.0, since))
    }
}

/// A whole folder path: `/Users/you/shop` on a Mac, `C:\Users\you\shop` on Windows.
pub fn is_folder(path: &str) -> bool {
    let b = path.as_bytes();
    path.starts_with('/') || (b.len() > 2 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/'))
}

/// What the deepest listed folder containing this project was given.
fn own<'a, T>(by_folder: &'a BTreeMap<String, T>, project: &str) -> Option<&'a T> {
    // Windows writes folders with \ and agents may report either, so both sides are compared with /.
    let folder = |path: &str| format!("{}/", path.replace('\\', "/").trim_end_matches('/'));
    let project = folder(project);
    by_folder
        .iter()
        .filter(|(path, _)| project.starts_with(&folder(path))) // /repo/a must not claim /repo/ab
        .max_by_key(|(path, _)| path.len())
        .map(|(_, value)| value)
}

/// The sound for this signal in this project, or None for silence.
pub fn sound_for<'a>(state: State, project: &str, cfg: &'a Config) -> Option<&'a str> {
    match own(&cfg.project_sounds, project).and_then(|sounds| sounds.get(state.name())) {
        Some(chosen) => chosen.as_deref(),
        None => cfg.sounds.get(state.name()).map(String::as_str),
    }
}

pub fn color_for(state: State, project: &str, cfg: &Config) -> (u8, u8, u8) {
    let default = state.default_color();
    let hex = if state == State::Finished { default } else { own(&cfg.colors, project).map_or(default, |c| c.as_str()) };
    let part = |at: usize| hex.get(at..at + 2).and_then(|pair| u8::from_str_radix(pair, 16).ok());
    match (part(1), part(3), part(5)) {
        (Some(r), Some(g), Some(b)) => (r, g, b),
        _ => color_for(state, "", &Config::default()), // a colour edited by hand into nonsense
    }
}

/// setPilot params for this instant. WiZ brightness runs 10..100.
pub fn frame(state: State, rgb: (u8, u8, u8), now: f64, since: f64, cfg: &Config) -> Pilot {
    let mut dimming = 100;
    // Signals stay bright; the colour says which it is. Thinking breathes gently, an alert flashes only if asked to.
    if state == State::Thinking {
        // 100 down to 30 and back every 4 s (60 was measured on the bulb and could not be seen), in steps of 10 to spare
        // the bulb packets. Timed by the clock, not by the session's last event, or every tool call would restart the breath.
        let depth = (1.0 - (now * std::f64::consts::TAU / BREATH_SECONDS).cos()) / 2.0;
        dimming = 100 - (depth * 7.0).round() as i64 * 10;
    }
    if state == State::NeedsPermission && now - since < cfg.flash_seconds {
        let beat = (now - since) % 1.2; // two 150 ms pulses, then a rest
        dimming = if beat < 0.15 || (0.3..0.45).contains(&beat) { 100 } else { 10 };
    }
    pilot(json!({"state": true, "r": rgb.0, "g": rgb.1, "b": rgb.2, "dimming": dimming}))
}

pub fn pilot(value: Value) -> Pilot {
    match value {
        Value::Object(map) => map,
        _ => Pilot::new(),
    }
}

/// Turn a getPilot result back into setPilot params. No snapshot means off.
pub fn restore_params(snapshot: Option<&Pilot>) -> Pilot {
    let Some(snapshot) = snapshot.filter(|s| s.get("state") == Some(&Value::Bool(true))) else {
        return pilot(json!({"state": false}));
    };
    let scene = snapshot.get("sceneId").and_then(Value::as_i64).unwrap_or(0) != 0;
    let keys: &[&str] = if scene { &["sceneId", "speed", "dimming"] } else { &["r", "g", "b", "c", "w", "temp", "dimming"] };
    let mut params = pilot(json!({"state": true}));
    for key in keys {
        if let Some(value) = snapshot.get(*key) {
            params.insert(key.to_string(), value.clone());
        }
    }
    params
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) || !text.is_ascii() {
        return None;
    }
    (0..text.len()).step_by(2).map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok()).collect()
}

/// The bytes of one setPilot. With a key it is signed the way newer firmware demands: the bulb checks an
/// HMAC-SHA256 of the params exactly as sent, with the time added last, and refuses a time about a minute old.
pub fn command(params: &Pilot, key: Option<&str>, now: f64) -> Vec<u8> {
    let Some(key) = key.and_then(unhex) else {
        return json!({"method": "setPilot", "params": params}).to_string().into_bytes();
    };
    let mut params = params.clone();
    params.insert("sigTs".into(), json!(now as i64));
    let signed = Value::Object(params).to_string(); // these exact bytes are both signed and sent
    let mut mac = Hmac::<Sha256>::new_from_slice(&key).expect("HMAC takes a key of any length");
    mac.update(signed.as_bytes());
    let signature = base64::engine::general_purpose::STANDARD.encode(mac.finalize().into_bytes());
    format!(r#"{{"method":"setPilot","env":"pro","params":{signed},"hmac":"{signature}"}}"#).into_bytes()
}

pub fn socket(timeout: Duration) -> Option<UdpSocket> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.set_read_timeout(Some(timeout)).ok()?;
    Some(socket)
}

pub fn set_pilot(socket: &UdpSocket, ip: &str, params: &Pilot, cfg: &Config) {
    // A failed send means the bulb or network is gone; the next frame retries.
    let _ = socket.send_to(&command(params, cfg.signing_key.as_deref(), now()), (ip, cfg.wiz_port));
}

pub fn result(reply: &[u8]) -> Option<Pilot> {
    match serde_json::from_slice::<Value>(reply).ok()?.get_mut("result")?.take() {
        Value::Object(map) => Some(map),
        _ => None,
    }
}

pub fn get_pilot(ip: &str, cfg: &Config) -> Option<Pilot> {
    let socket = socket(Duration::from_millis(700))?;
    let mut reply = [0u8; 2048];
    (0..3).find_map(|_| {
        socket.send_to(GET_PILOT, (ip, cfg.wiz_port)).ok()?;
        let (size, _) = socket.recv_from(&mut reply).ok()?;
        result(&reply[..size])
    })
}

pub fn is_chosen(pilot: Option<&Pilot>, cfg: &Config) -> bool {
    match (pilot, &cfg.bulb_mac) {
        (None, _) => false,
        (Some(_), None) => true,
        (Some(pilot), Some(mac)) => pilot.get("mac").and_then(Value::as_str) == Some(mac),
    }
}

/// Ask every address on the local network; call `found` for each bulb as it answers, until it returns true.
pub fn sweep(cfg: &Config, mut found: impl FnMut(&str, Pilot) -> bool) {
    // shortcut: assumes a /24 home network; set bulb_ip by hand on anything larger
    let local = UdpSocket::bind("0.0.0.0:0").and_then(|probe| {
        probe.connect("192.0.2.1:9")?; // sends nothing; only reveals which local address routes out
        probe.local_addr()
    });
    let (Ok(local), Some(socket)) = (local, socket(Duration::from_millis(100))) else {
        return; // no network
    };
    let local = local.ip().to_string();
    let Some((prefix, _)) = local.rsplit_once('.') else {
        return;
    };
    for host in 1..255 {
        let _ = socket.send_to(GET_PILOT, (format!("{prefix}.{host}"), cfg.wiz_port));
    }
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut reply = [0u8; 2048];
    while Instant::now() < deadline {
        if let Ok((size, from)) = socket.recv_from(&mut reply) {
            if let Some(pilot) = result(&reply[..size]) {
                if found(&from.ip().to_string(), pilot) {
                    return;
                }
            }
        }
    }
}

/// The address of the chosen bulb, or of the first bulb to answer when none was chosen.
pub fn discover(cfg: &Config) -> Option<String> {
    let mut address = None;
    sweep(cfg, |ip, pilot| {
        if is_chosen(Some(&pilot), cfg) {
            address = Some(ip.to_string());
        }
        address.is_some()
    });
    address
}

/// The bulb being driven now and what it was doing before, so a stop can hand it back.
pub type Held = Arc<Mutex<Option<(String, Option<Pilot>)>>>;

/// Put the bulb back as it was. Sent three times: UDP gives no delivery guarantee.
pub fn give_back(held: &Held, cfg: &Config) {
    if let (Some((ip, snapshot)), Some(socket)) = (held.lock().unwrap().take(), socket(Duration::from_millis(100))) {
        for _ in 0..3 {
            set_pilot(&socket, &ip, &restore_params(snapshot.as_ref()), cfg);
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

/// Read one `POST /event`: the session it is about, its new state (`None` when it ended) and the event itself.
/// The query string lets a hook pipe its raw payload (cwd, session_id) and name the state in the URL.
pub fn parse_event(query: &str, body: &[u8]) -> Result<(Key, Option<State>, Pilot), &'static str> {
    let mut event = match serde_json::from_slice::<Value>(if body.is_empty() { b"{}" } else { body }) {
        Ok(Value::Object(map)) => map,
        Ok(_) => return Err("body must be a JSON object"),
        Err(_) => return Err("body is not JSON"),
    };
    // shortcut: query values are used as written; decode %xx when a hook needs to send more than plain words
    for (name, value) in query.split('&').filter_map(|pair| pair.split_once('=')) {
        event.insert(name.to_string(), json!(value));
    }
    let text = |name: &str| event.get(name).and_then(Value::as_str).filter(|value| !value.is_empty());
    let state = match text("state") {
        Some("idle") => None,
        Some(name) => Some(State::parse(name).ok_or("state must be thinking, needs_permission, finished or idle")?),
        None => return Err("state must be thinking, needs_permission, finished or idle"),
    };
    let project = text("project").or(text("cwd")).ok_or("project (or cwd) is required")?.to_string();
    let session = match event.get("session_id") {
        Some(Value::String(id)) => id.clone(),
        Some(Value::Null) | None => String::new(),
        Some(other) => other.to_string(),
    };
    Ok(((project, session), state, event))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> Config {
        Config { colors: BTreeMap::from([("/repo/a".into(), "#102030".into())]), ..Config::default() }
    }

    fn board(sessions: &[(&str, &str, State, f64)]) -> Board {
        let mut board = Board::default();
        for (project, id, state, t) in sessions {
            board.sessions.insert((project.to_string(), id.to_string()), (*state, *t));
        }
        board
    }

    #[test]
    fn highest_priority_wins_then_most_recent() {
        let mut b = board(&[
            ("/a", "1", State::Thinking, 100.0),
            ("/b", "1", State::NeedsPermission, 90.0),
            ("/c", "1", State::NeedsPermission, 95.0),
        ]);
        assert_eq!(b.aggregate(101.0, &cfg()), Some((State::NeedsPermission, "/c".into(), 95.0)));
    }

    #[test]
    fn finished_cuts_in_over_thinking_for_its_hold() {
        let mut b = board(&[("/a", "", State::Thinking, 0.0), ("/b", "", State::Finished, 1.0)]);
        assert_eq!(b.aggregate(2.0, &cfg()).unwrap().1, "/b"); // green shows although /a is still working
        assert_eq!(b.aggregate(9.5, &cfg()).unwrap().1, "/a"); // and gives the bulb back after its 8 seconds
    }

    #[test]
    fn expiry_per_state() {
        let mut b = board(&[("/a", "", State::Thinking, 0.0), ("/b", "", State::Finished, 0.0), ("/c", "", State::NeedsPermission, 0.0)]);
        assert_eq!(b.aggregate(9.0, &cfg()).unwrap().0, State::NeedsPermission);
        assert!(!b.sessions.contains_key(&("/b".into(), "".into()))); // finished released after its hold
        assert_eq!(b.aggregate(901.0, &cfg()).unwrap().0, State::NeedsPermission);
        assert!(!b.sessions.contains_key(&("/a".into(), "".into()))); // crashed thinking session expired
        assert_eq!(b.aggregate(7201.0, &cfg()), None);
    }

    #[test]
    fn repo_colour_by_prefix_but_finished_stays_green() {
        assert_eq!(color_for(State::Thinking, "/repo/a/sub", &cfg()), (0x10, 0x20, 0x30));
        assert_eq!(color_for(State::Thinking, "/other", &cfg()), (0x00, 0xD2, 0xFF));
        assert_eq!(color_for(State::Thinking, "/repo/ab", &cfg()), (0x00, 0xD2, 0xFF));
        let nested = Config {
            colors: BTreeMap::from([("/repo".into(), "#000001".into()), ("/repo/a".into(), "#000002".into())]),
            ..Config::default()
        };
        assert_eq!(color_for(State::Thinking, "/repo/a/x", &nested), (0, 0, 2)); // most specific path wins
        assert_eq!(color_for(State::Finished, "/repo/a", &cfg()), (0x00, 0xFF, 0x00));
        let broken = Config { colors: BTreeMap::from([("/repo".into(), "#zz".into())]), ..Config::default() };
        assert_eq!(color_for(State::Thinking, "/repo", &broken), (0x00, 0xD2, 0xFF));
    }

    #[test]
    fn frames() {
        let dim = |state, now| frame(state, (1, 2, 3), now, 0.0, &cfg())["dimming"].as_i64().unwrap();
        assert_eq!(dim(State::NeedsPermission, 0.2), 100); // by default nothing dims, not even an alert
        let flashing = Config { flash_seconds: 30.0, ..cfg() };
        let dim = |state, now| frame(state, (1, 2, 3), now, 0.0, &flashing)["dimming"].as_i64().unwrap();
        let breath: Vec<i64> = (0..=40).map(|t| dim(State::Thinking, t as f64 / 10.0)).collect();
        let mid_breath = frame(State::Thinking, (1, 2, 3), 2.0, 1.9, &flashing)["dimming"].as_i64().unwrap();
        assert_eq!(mid_breath, 30); // a tool call a moment ago does not restart the breath
        assert_eq!((breath[0], breath[20], breath[40]), (100, 30, 100)); // a breath you can see, never dark
        assert!(breath.iter().all(|d| (30..=100).contains(d) && d % 10 == 0));
        assert!((0..16).all(|t| dim(State::Finished, t as f64 / 4.0) == 100)); // steady, never dimmed
        let flash: Vec<i64> = [0.05, 0.2, 0.35, 0.8].iter().map(|t| dim(State::NeedsPermission, *t)).collect();
        assert_eq!(flash, [100, 10, 100, 10]);
        assert_eq!(dim(State::NeedsPermission, 31.2), 100); // solid after the flash
        let sent = frame(State::Finished, (1, 2, 3), 0.0, 0.0, &cfg());
        assert_eq!(sent.keys().collect::<Vec<_>>(), ["state", "r", "g", "b", "dimming"]);
    }

    #[test]
    fn signed_command_matches_known_answer() {
        // Known answer from pywizlight's tests for firmware that demands signed commands.
        let params = pilot(json!({"state": true}));
        let sent = String::from_utf8(command(&params, Some("00112233445566778899aabbccddeeff"), 1790441723.9)).unwrap();
        assert_eq!(
            sent,
            r#"{"method":"setPilot","env":"pro","params":{"state":true,"sigTs":1790441723},"hmac":"vARMv4JpVsxYabcBovABd25ISBzYT8+71v0CUtpU1sg="}"#
        );
        let plain: Value = serde_json::from_slice(&command(&params, None, 0.0)).unwrap();
        assert_eq!(plain, json!({"method": "setPilot", "params": {"state": true}}));
    }

    #[test]
    fn thinking_project_keeps_the_bulb_for_its_turn() {
        let mut b = board(&[("/a", "1", State::Thinking, 100.0)]);
        let c = cfg();
        let shows = |b: &mut Board, now| b.aggregate(now, &c).unwrap().1;
        assert_eq!(shows(&mut b, 100.0), "/a");
        b.sessions.insert(("/b".into(), "2".into()), (State::Thinking, 101.0)); // more recent, but /a holds the bulb
        assert_eq!(shows(&mut b, 101.0), "/a");
        b.sessions.insert(("/c".into(), "3".into()), (State::NeedsPermission, 102.0)); // an alert cuts in at once
        assert_eq!(shows(&mut b, 102.0), "/c");
        b.sessions.remove(&("/c".into(), "3".into()));
        assert_eq!(shows(&mut b, 103.0), "/a");
        assert_eq!(shows(&mut b, 100.0 + TURN_SECONDS), "/b"); // turn over
        b.sessions.remove(&("/b".into(), "2".into())); // the holder stopped: the bulb moves on without waiting
        assert_eq!(shows(&mut b, 100.0 + TURN_SECONDS + 1.0), "/a");
    }

    #[test]
    fn restore() {
        assert_eq!(restore_params(None), pilot(json!({"state": false})));
        assert_eq!(restore_params(Some(&pilot(json!({"state": false, "temp": 2700})))), pilot(json!({"state": false})));
        let white = pilot(json!({"state": true, "sceneId": 0, "temp": 2700, "dimming": 50, "rssi": -60, "mac": "x"}));
        assert_eq!(restore_params(Some(&white)), pilot(json!({"state": true, "temp": 2700, "dimming": 50})));
        let scene = pilot(json!({"state": true, "sceneId": 4, "speed": 100, "temp": 2700, "dimming": 50}));
        assert_eq!(restore_params(Some(&scene)), pilot(json!({"state": true, "sceneId": 4, "speed": 100, "dimming": 50})));
    }

    #[test]
    fn chosen_bulb_is_matched_by_hardware_id() {
        let bulb = pilot(json!({"mac": "aabbccddeeff"}));
        assert!(get_pilot("127.0.0.1", &Config { wiz_port: 9, ..Config::default() }).is_none()); // nothing answers there
        assert!(is_chosen(Some(&bulb), &cfg()));
        assert!(!is_chosen(None, &cfg()));
        let chosen = Config { bulb_mac: Some("aabbccddeeff".into()), ..Config::default() };
        assert!(is_chosen(Some(&bulb), &chosen));
        assert!(!is_chosen(Some(&pilot(json!({"mac": "000000000000"}))), &chosen));
    }

    #[test]
    fn events_are_read_and_bad_ones_refused() {
        let (key, state, event) = parse_event("agent=claude&state=thinking", br#"{"cwd":"/repo","session_id":"s"}"#).unwrap();
        assert_eq!((key, state, event["agent"].as_str()), (("/repo".into(), "s".into()), Some(State::Thinking), Some("claude")));
        assert_eq!(parse_event("state=idle", br#"{"project":"/repo"}"#).unwrap().1, None);
        for (query, body) in [
            ("state=dancing", &br#"{"cwd":"/repo"}"#[..]),
            ("state=thinking", b"{}"),
            ("state=thinking", b"[1]"),
            ("state=thinking", b"not json"),
            ("", br#"{"cwd":"/repo"}"#),
        ] {
            assert!(parse_event(query, body).is_err(), "{query}");
        }
    }

    #[test]
    fn record_keeps_tool_name_counts_calls_and_follows_a_session_across_folders() {
        let mut b = Board::default();
        let key: Key = ("/repo".into(), "s".into());
        assert!(b.record(key.clone(), Some(State::Thinking), &pilot(json!({"agent": "claude"})), 100.0));
        // the same session after `cd`: still one session, in the folder it started in
        let moved: Key = ("/repo/web".into(), "s".into());
        assert!(!b.record(moved.clone(), Some(State::Thinking), &pilot(json!({"tool_name": "Edit", "tool_input": {"secret": 1}})), 101.0));
        assert!(b.record(key.clone(), Some(State::NeedsPermission), &pilot(json!({"tool_name": "Bash"})), 102.0));
        assert_eq!(b.sessions.len(), 1);
        assert_eq!(b.sessions[&key], (State::NeedsPermission, 102.0));
        assert_eq!(b.info[&key], Info { agent: "claude".into(), tool: Some("Bash".into()), calls: 1, started: 100.0, ..Info::default() });
        b.record(moved, None, &Pilot::new(), 103.0);
        assert!(b.sessions.is_empty() && b.info.is_empty());
        b.record(("/a".into(), "".into()), Some(State::Thinking), &Pilot::new(), 104.0); // no session id: folders stay separate
        b.record(("/b".into(), "".into()), Some(State::Thinking), &Pilot::new(), 105.0);
        assert_eq!(b.sessions.len(), 2);
    }

    #[test]
    fn helpers_are_listed_without_changing_the_sessions_state() {
        let mut b = Board::default();
        let key: Key = ("/repo".into(), "s".into());
        let prompt =
            pilot(json!({"hook_event_name": "UserPromptSubmit", "prompt": "\n<task-notification>\n  Ship version 2.4  \nand more"}));
        b.record(key.clone(), Some(State::Thinking), &prompt, 100.0);
        assert_eq!(b.info[&key].task.as_deref(), Some("Ship version 2.4")); // first line only
        let start = |id: &str| pilot(json!({"sub": "start", "agent_id": id, "agent_type": "Explore"}));
        let stop = |id: &str| pilot(json!({"sub": "stop", "agent_id": id}));
        b.record(key.clone(), Some(State::Thinking), &start("a"), 101.0);
        b.record(key.clone(), Some(State::Thinking), &start("a"), 101.5); // told twice: still one
        b.record(key.clone(), Some(State::Thinking), &start("b"), 102.0);
        b.record(key.clone(), Some(State::Thinking), &stop("a"), 103.0);
        b.record(key.clone(), Some(State::Thinking), &stop("never-started"), 103.0);
        let subs: Vec<_> = b.info[&key].subs.iter().map(|s| (s.id.as_str(), s.kind.as_str(), s.ended)).collect();
        assert_eq!(subs, [("a", "Explore", Some(103.0)), ("b", "Explore", None)]);
        // the session finishes, then a background helper stops: it must stay finished, at its own time
        b.record(key.clone(), Some(State::Finished), &Pilot::new(), 104.0);
        assert!(!b.record(key.clone(), Some(State::Thinking), &stop("b"), 105.0));
        assert_eq!(b.sessions[&key], (State::Finished, 104.0));
        assert_eq!(b.info[&key].subs[1].ended, Some(105.0));
        // a helper for a session we do not know is ignored, not turned into a session
        b.record(("/other".into(), "x".into()), Some(State::Thinking), &start("z"), 106.0);
        assert_eq!(b.sessions.len(), 1);
        b.record(key.clone(), Some(State::Thinking), &prompt, 107.0); // the next task starts a fresh list
        assert!(b.info[&key].subs.is_empty());
        for n in 0..MAX_SUBS + 3 {
            b.record(key.clone(), Some(State::Thinking), &start(&n.to_string()), 108.0);
        }
        assert_eq!(b.info[&key].subs.len(), MAX_SUBS);
    }

    #[test]
    fn sounds_by_project() {
        let cfg: Config = serde_json::from_value(json!({
            "sounds": {"finished": "Hero", "needs_permission": "Glass"},
            "project_sounds": {"/repo": {"finished": null}, "/repo/api": {"finished": "Ping"}},
        }))
        .unwrap();
        assert_eq!(sound_for(State::Finished, "/other", &cfg), Some("Hero"));
        assert_eq!(sound_for(State::Finished, "/repo/web", &cfg), None); // silenced for this project
        assert_eq!(sound_for(State::Finished, "/repo/api", &cfg), Some("Ping"));
        assert_eq!(sound_for(State::NeedsPermission, "/repo", &cfg), Some("Glass")); // left out: the usual sound
        assert_eq!(sound_for(State::Thinking, "/repo", &cfg), None);
    }

    #[test]
    fn folders_match_on_mac_and_windows() {
        assert!(is_folder("/Users/you/shop") && is_folder(r"C:\Users\you\shop") && is_folder("d:/code"));
        assert!(!is_folder("shop") && !is_folder("C:shop") && !is_folder(""));
        let by: BTreeMap<String, u8> = [("/repo/a".to_string(), 1), (r"C:\code\shop".to_string(), 2)].into();
        assert_eq!(own(&by, "/repo/a/deep"), Some(&1));
        assert_eq!(own(&by, "/repo/ab"), None);
        assert_eq!(own(&by, r"C:\code\shop\web"), Some(&2));
        assert_eq!(own(&by, "C:/code/shop"), Some(&2));
        assert_eq!(own(&by, r"C:\code\shopping"), None);
    }
}
