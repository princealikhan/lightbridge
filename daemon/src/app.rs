//! Everything that touches the computer: the web server the page and Claude Code talk to, saved settings,
//! the light loop, sounds, Claude Code's hooks and the login item.

use crate::*;
use base64::Engine;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::RwLock;

/// What the page may set, with sane bounds.
const LIMITS: [(&str, f64, f64); 4] = [
    ("session_ttl_seconds", 30.0, 86400.0),
    ("permission_ttl_seconds", 60.0, 604800.0),
    ("finished_hold_seconds", 0.0, 600.0),
    ("flash_seconds", 0.0, 3600.0),
];
/// Claude Code hook event -> the state it reports. PreToolUse is left out on purpose: it fires just
/// before PermissionRequest, and the two async hooks could land in the wrong order.
/// The two Subagent events only add to a session's list of helpers; `sub` tells `record` not to touch its state.
const HOOK_EVENTS: [(&str, &str); 10] = [
    ("UserPromptSubmit", "thinking"),
    ("PostToolUse", "thinking"),
    ("PostToolUseFailure", "thinking"),
    ("PermissionRequest", "needs_permission"),
    ("Notification", "needs_permission"),
    ("Stop", "finished"),
    ("Interrupt", "idle"),
    ("SessionEnd", "idle"),
    ("SubagentStart", "thinking&sub=start"),
    ("SubagentStop", "thinking&sub=stop"),
];
const HOOK_TAG: &str = "/event?agent=claude&state="; // how we recognise our own hooks in the settings file
const SIGNALS: [&str; 2] = ["needs_permission", "finished"]; // the states that may play a sound
const SYSTEM_SOUNDS: &str = "/System/Library/Sounds"; // the sounds that come with macOS
const OFFERED_SOUNDS: [&str; 9] = ["Done", "Fah", "Nudge", "Funk", "Glass", "Hero", "Ping", "Pop", "Submarine"]; // the ones the page lists
/// LightBridge's own chimes, made for it and under its licence. Written to `built-in-sounds` at start so the player has files.
const BUILT_IN_SOUNDS: [(&str, &[u8]); 3] = [
    ("Nudge", include_bytes!("../../assets/sounds/Nudge.mp3")),
    ("Done", include_bytes!("../../assets/sounds/Done.mp3")),
    ("Fah", include_bytes!("../../assets/sounds/Fah.mp3")),
];
const MAX_SOUND: usize = 2 * 1024 * 1024; // a sound effect, not a song

/// Why a request was refused: the HTTP status and a sentence for the page to show.
type Refusal = (u16, String);

fn refuse<T>(why: impl Into<String>) -> Result<T, Refusal> {
    Err((400, why.into()))
}

fn failed(problem: impl std::fmt::Display) -> Refusal {
    (500, problem.to_string())
}

#[derive(Default, Clone)]
struct Bulb {
    ip: Option<String>,
    answering: bool,
    checked: f64,
    writes: Option<&'static str>,
}

pub struct App {
    /// The folder holding `config.json` and `sounds/`.
    pub home: PathBuf,
    /// The folder holding the built page. It is `web/dist` inside `home` unless the caller says otherwise.
    pub page: PathBuf,
    pub port: u16,
    pub cfg: RwLock<Config>,
    /// Why `config.json` could not be read at start, if it could not. Nothing is saved until it is mended.
    pub config_problem: Option<String>,
    pub board: Mutex<Board>,
    pub held: Held,
    bulb: Mutex<Bulb>,
    /// ip -> getPilot result from the last search; the only addresses the page may ask to flash
    seen: Mutex<BTreeMap<String, Pilot>>,
    checking: AtomicBool,
    pub settings_file: PathBuf, // Claude Code's settings
    pub login_file: PathBuf,    // the macOS login item
}

pub enum Reply {
    Json(u16, Value),
    Empty,
    File(Vec<u8>, &'static str),
}

fn user_folder() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").or(std::env::var_os("USERPROFILE")).unwrap_or_default())
}

fn is_hex(text: &str, length: usize) -> bool {
    text.len() == length && text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn is_color(value: &Value) -> bool {
    value.as_str().is_some_and(|c| c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit()))
}

/// A name safe to use as a file name.
fn sound_name(name: &Value) -> Result<String, Refusal> {
    let name = name.as_str().unwrap_or("");
    let name = if name.to_ascii_lowercase().ends_with(".mp3") { &name[..name.len() - 4] } else { name };
    let kept: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || " _-".contains(*c)).collect();
    let kept: String = kept.trim().chars().take(40).collect();
    if kept.is_empty() {
        return refuse("use a name made of letters or numbers");
    }
    Ok(kept)
}

impl App {
    pub fn new(home: PathBuf, port: Option<u16>) -> Result<App, String> {
        let home = home.canonicalize().map_err(|_| format!("there is no folder {}", home.display()))?;
        let built_in = home.join("built-in-sounds");
        let _ = std::fs::create_dir_all(&built_in); // if this fails the chimes are missing and everything else works
        for (name, bytes) in BUILT_IN_SOUNDS {
            let _ = std::fs::write(built_in.join(format!("{name}.mp3")), bytes);
        }
        // A settings file broken by hand must not leave a blank window: run on the defaults and say so on the page.
        let (cfg, config_problem) = match Config::load(&home.join("config.json")) {
            Ok(cfg) => (cfg, None),
            Err(problem) => (Config::default(), Some(problem)),
        };
        Ok(App {
            config_problem,
            port: port.unwrap_or(cfg.port),
            cfg: RwLock::new(cfg),
            board: Mutex::default(),
            held: Held::default(),
            bulb: Mutex::default(),
            seen: Mutex::default(),
            checking: AtomicBool::new(false),
            settings_file: user_folder().join(".claude/settings.json"),
            login_file: user_folder().join("Library/LaunchAgents/local.lightbridge.plist"),
            page: home.join("web/dist"),
            home,
        })
    }

    pub fn cfg(&self) -> Config {
        self.cfg.read().unwrap().clone()
    }

    /// Stopped while driving the bulb (quit, logout, Ctrl-C): put it back first, or it stays on our colour.
    pub fn give_back(&self) {
        give_back(&self.held, &self.cfg());
    }

    /// The light loop: take the bulb over while any session is live, hand it back when none is. Never returns.
    pub fn run(&self) {
        let socket = socket(Duration::from_millis(100)).expect("no network socket");
        let mut next_discover = 0.0;
        let (mut last, mut last_sent): (Option<Pilot>, f64) = (None, 0.0);
        loop {
            let now = now();
            let cfg = self.cfg();
            let winner = self.board.lock().unwrap().aggregate(now, &cfg);
            let mut owning = self.held.lock().unwrap().is_some();
            if winner.is_some() && !owning {
                let mut ip = cfg.bulb_ip.clone().or(self.bulb.lock().unwrap().ip.clone());
                let mut snapshot = ip.as_deref().and_then(|ip| get_pilot(ip, &cfg));
                if cfg.bulb_ip.is_none() && !is_chosen(snapshot.as_ref(), &cfg) && now >= next_discover {
                    // No answer, or the wrong bulb: first use, a new choice, or the router gave the bulb a new address.
                    ip = discover(&cfg);
                    self.bulb.lock().unwrap().ip = ip.clone();
                    next_discover = now + 30.0;
                    snapshot = ip.as_deref().and_then(|ip| get_pilot(ip, &cfg));
                }
                // A bulb we found must answer before we drive it; an address the user typed is trusted.
                if let Some(ip) = ip.filter(|_| snapshot.is_some() || cfg.bulb_ip.is_some()) {
                    *self.held.lock().unwrap() = Some((ip, snapshot));
                    owning = true;
                }
            }
            match winner {
                Some((state, project, since)) if owning => {
                    let params = frame(state, color_for(state, &project, &cfg), now, since, &cfg);
                    // the resend is because UDP gives no delivery guarantee
                    if last.as_ref() != Some(&params) || now - last_sent > 2.0 {
                        if let Some((ip, _)) = self.held.lock().unwrap().as_ref() {
                            set_pilot(&socket, ip, &params, &cfg);
                        }
                        (last, last_sent) = (Some(params), now);
                    }
                }
                None if owning => {
                    give_back(&self.held, &cfg);
                    last = None;
                }
                _ => {}
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    // ---------- settings ----------

    /// Why these settings cannot be saved, or None if they can.
    pub fn config_error(&self, changes: &Pilot) -> Option<String> {
        let names = self.sound_files();
        let known = |name: &Value| name.as_str().is_some_and(|name| names.contains_key(name));
        for (key, value) in changes {
            let limit = LIMITS.iter().find(|(name, _, _)| name == key);
            let problem = match key.as_str() {
                "colors" => (!value.as_object().is_some_and(|colors| colors.iter().all(|(p, c)| is_folder(p) && is_color(c))))
                    .then(|| "colors must map full folder paths to #RRGGBB".to_string()),
                "sounds" => {
                    (!value.as_object().is_some_and(|sounds| sounds.iter().all(|(s, n)| SIGNALS.contains(&s.as_str()) && known(n))))
                        .then(|| "sounds must map needs_permission or finished to one of the sounds on this computer".to_string())
                }
                "project_sounds" => (!value.as_object().is_some_and(|projects| {
                    projects.iter().all(|(path, own)| {
                        is_folder(path)
                            && own
                                .as_object()
                                .is_some_and(|own| own.iter().all(|(s, n)| SIGNALS.contains(&s.as_str()) && (n.is_null() || known(n))))
                    })
                }))
                .then(|| "project_sounds must map full folder paths to a sound, or null, for needs_permission or finished".to_string()),
                "bulb_ip" => (!(value.is_null() || value.as_str().is_some_and(|ip| ip.parse::<std::net::Ipv4Addr>().is_ok())))
                    .then(|| "the bulb address must look like 192.168.1.23".to_string()),
                "signing_key" => (!(value.is_null() || value.as_str().is_some_and(|key| is_hex(key, 32))))
                    .then(|| "the key must be 32 characters, using only 0-9 and a-f".to_string()),
                "bulb_mac" => (!(value.is_null() || value.as_str().is_some_and(|mac| is_hex(mac, 12))))
                    .then(|| "bulb_mac must be the bulb's 12-character hardware id".to_string()),
                _ => match limit {
                    Some((_, low, high)) => (!value.as_f64().is_some_and(|n| (*low..=*high).contains(&n)))
                        .then(|| format!("{key} must be a number from {low} to {high}")),
                    None => Some(format!("unknown setting: {key}")),
                },
            };
            if problem.is_some() {
                return problem;
            }
        }
        None
    }

    /// Write these settings into `config.json`, keeping everything else in it, and use them from now on.
    pub fn save_config(&self, changes: Pilot) -> Result<(), Refusal> {
        static SAVING: Mutex<()> = Mutex::new(()); // two saves at once would each write back the other's old values
        let _one_at_a_time = SAVING.lock().unwrap();
        let file = self.home.join("config.json");
        let mut saved = match std::fs::read_to_string(&file) {
            // a file broken by hand is left alone, not overwritten
            Ok(text) => serde_json::from_str::<Pilot>(&text).map_err(|_| failed("config.json is not valid JSON, so nothing was saved"))?,
            Err(problem) if problem.kind() == std::io::ErrorKind::NotFound => Pilot::new(),
            Err(problem) => return Err(failed(format!("config.json could not be read ({problem}), so nothing was saved"))),
        };
        saved.extend(changes);
        let saved = Value::Object(saved);
        let cfg: Config = serde_json::from_value(saved.clone()).map_err(failed)?;
        let text = serde_json::to_string_pretty(&saved).map_err(failed)?;
        // Written beside the file and moved into place, so a crash mid-write cannot leave half a file.
        let fresh = self.home.join("config.json.new");
        std::fs::write(&fresh, text + "\n").map_err(failed)?;
        #[cfg(unix)] // it can hold the bulb key: no other user of this computer may read it
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&fresh, std::fs::Permissions::from_mode(0o600));
        }
        std::fs::rename(&fresh, &file).map_err(failed)?;
        *self.cfg.write().unwrap() = cfg;
        Ok(())
    }

    // ---------- the bulb ----------

    /// Does the bulb obey us? Sends the state it is already in, so nothing changes, and reads the answer.
    fn write_check(&self, ip: &str, pilot: &Pilot, cfg: &Config) -> Option<&'static str> {
        let socket = socket(Duration::from_secs(1))?;
        let same = crate::pilot(json!({"state": pilot.get("state") == Some(&Value::Bool(true))}));
        let mut reply = [0u8; 2048];
        // three tries: a busy bulb drops the odd packet
        let answer = (0..3).find_map(|_| {
            socket.send_to(&command(&same, cfg.signing_key.as_deref(), now()), (ip, cfg.wiz_port)).ok()?;
            let (size, _) = socket.recv_from(&mut reply).ok()?;
            serde_json::from_slice::<Value>(&reply[..size]).ok()
        })?;
        Some(match (answer.get("error"), &cfg.signing_key) {
            (None, _) => "ok",
            (Some(_), Some(_)) => "wrong_key",
            (Some(_), None) => "needs_key",
        })
    }

    pub fn check_bulb(&self) -> Value {
        let cfg = self.cfg();
        let mut ip = cfg.bulb_ip.clone().or(self.bulb.lock().unwrap().ip.clone());
        let pilot = ip.as_deref().and_then(|ip| get_pilot(ip, &cfg));
        let mut answering = if cfg.bulb_ip.is_some() { pilot.is_some() } else { is_chosen(pilot.as_ref(), &cfg) };
        if !answering && cfg.bulb_ip.is_none() {
            ip = discover(&cfg); // a reply to the search is itself an answer
            answering = ip.is_some();
        }
        let pilot = ip.as_deref().filter(|_| answering).and_then(|ip| get_pilot(ip, &cfg));
        let writes = match (&ip, &pilot) {
            (Some(ip), Some(pilot)) => self.write_check(ip, pilot, &cfg),
            _ => None,
        };
        *self.bulb.lock().unwrap() = Bulb { ip: ip.clone(), answering, checked: now(), writes };
        json!({"ip": ip, "answering": answering, "checked": true, "writes": writes})
    }

    /// Every bulb on the network, so the page can offer a choice without anyone typing an address.
    fn find_bulbs(&self) -> Value {
        let mut seen = BTreeMap::new();
        sweep(&self.cfg(), |ip, pilot| {
            seen.insert(ip.to_string(), pilot);
            false
        });
        let bulbs: Vec<Value> = seen
            .iter()
            .map(|(ip, pilot)| json!({"ip": ip, "mac": pilot.get("mac"), "on": pilot.get("state") == Some(&Value::Bool(true))}))
            .collect();
        *self.seen.lock().unwrap() = seen;
        let mut found = self.check_bulb();
        found["bulbs"] = json!(bulbs);
        found
    }

    /// Blink one bulb a few times, then put it back, so a person can see which lamp it is.
    fn flash(&self, ip: &str) {
        let cfg = self.cfg();
        let (Some(socket), snapshot) = (socket(Duration::from_millis(100)), get_pilot(ip, &cfg)) else {
            return;
        };
        for dimming in [100, 10, 100, 10, 100, 10] {
            set_pilot(&socket, ip, &pilot(json!({"state": true, "r": 0, "g": 210, "b": 255, "dimming": dimming})), &cfg);
            std::thread::sleep(Duration::from_millis(350));
        }
        set_pilot(&socket, ip, &restore_params(snapshot.as_ref()), &cfg);
    }

    /// The last known answer. It is refreshed in the background so the page never waits on the network.
    fn bulb_status(self: &Arc<Self>) -> Value {
        let bulb = self.bulb.lock().unwrap().clone();
        if now() - bulb.checked > 15.0 && !self.checking.swap(true, Ordering::SeqCst) {
            let app = self.clone();
            std::thread::spawn(move || {
                app.check_bulb();
                app.checking.store(false, Ordering::SeqCst);
            });
        }
        json!({"ip": bulb.ip, "answering": bulb.answering, "checked": bulb.checked > 0.0, "writes": bulb.writes})
    }

    // ---------- sounds ----------

    fn own_sounds(&self) -> PathBuf {
        self.home.join("sounds") // MP3s the person added from the page
    }

    fn own_sound_names(&self) -> Vec<String> {
        self.sound_files().into_iter().filter(|(_, file)| file.starts_with(self.own_sounds())).map(|(name, _)| name).collect()
    }

    /// The sounds the page lists: a short pick of the system's, the person's own, and any already chosen.
    /// Every system sound still plays if `config.json` names it; fourteen in a menu was simply too many.
    fn offered_sounds(&self, cfg: &Config) -> Vec<String> {
        if !cfg!(target_os = "macos") {
            return Vec::new(); // nothing can play them here yet, and an empty list is how the page knows to say so
        }
        let own = self.own_sound_names();
        let chosen: Vec<&String> =
            cfg.sounds.values().chain(cfg.project_sounds.values().flat_map(|sounds| sounds.values().flatten())).collect();
        self.sound_files()
            .into_keys()
            .filter(|name| OFFERED_SOUNDS.contains(&name.as_str()) || own.contains(name) || chosen.contains(&name))
            .collect()
    }

    /// Every sound by name. One the person added wins over a system sound of the same name.
    pub fn sound_files(&self) -> BTreeMap<String, PathBuf> {
        let mut files = BTreeMap::new();
        for (folder, kind) in
            [(PathBuf::from(SYSTEM_SOUNDS), "aiff"), (self.home.join("built-in-sounds"), "mp3"), (self.own_sounds(), "mp3")]
        {
            for file in std::fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path()) {
                if let (Some(name), true) = (file.file_stem().and_then(|n| n.to_str()), file.extension().is_some_and(|e| e == kind)) {
                    files.insert(name.to_string(), file.clone());
                }
            }
        }
        files
    }

    /// Play a sound on the computer's current output. Without the sound or the player, stay silent.
    pub fn play(&self, name: &str) {
        // Only a file found among the known sounds ever reaches the command.
        // shortcut: the Mac's own player; use the `rodio` library when this is built for Windows.
        if let Some(file) = self.sound_files().get(name) {
            if let Ok(mut player) = Command::new("afplay").arg(file).spawn() {
                std::thread::spawn(move || player.wait()); // so finished players do not pile up
            }
        }
    }

    /// Keep an uploaded MP3 in the sounds folder. Returns the name it can be chosen by.
    pub fn add_sound(&self, name: &Value, data: &Value) -> Result<String, Refusal> {
        let name = sound_name(name)?;
        let audio = base64::engine::general_purpose::STANDARD.decode(data.as_str().unwrap_or("")).unwrap_or_default();
        if !(audio.starts_with(b"ID3") || (audio.len() > 1 && audio[0] == 0xFF && audio[1] & 0xE0 == 0xE0)) {
            return refuse("that is not an MP3 file");
        }
        if audio.len() > MAX_SOUND {
            return refuse("the file is too big: keep it under 2 MB");
        }
        std::fs::create_dir_all(self.own_sounds()).map_err(failed)?;
        std::fs::write(self.own_sounds().join(format!("{name}.mp3")), audio).map_err(failed)?;
        Ok(name)
    }

    /// Change every place a sound is chosen: `swap` returns the new name, or None to forget it.
    fn rechoose(&self, swap: impl Fn(&str) -> Option<String>) -> Result<(), Refusal> {
        let cfg = self.cfg();
        let sounds: BTreeMap<_, _> = cfg.sounds.iter().filter_map(|(signal, name)| Some((signal, swap(name)?))).collect();
        let by_project: BTreeMap<_, BTreeMap<_, _>> = cfg
            .project_sounds
            .iter()
            .map(|(path, own)| {
                let own = own.iter().filter_map(|(signal, name)| match name {
                    Some(name) => Some((signal, Some(swap(name)?))),
                    None => Some((signal, None)),
                });
                (path, own.collect())
            })
            .collect();
        self.save_config(pilot(json!({"sounds": sounds, "project_sounds": by_project})))
    }

    /// Rename an MP3 the person added, wherever it was chosen too. Returns the new name.
    pub fn rename_sound(&self, name: &Value, to: &Value) -> Result<String, Refusal> {
        let name = name.as_str().unwrap_or("");
        if !self.own_sound_names().iter().any(|own| own == name) {
            return refuse("that is not a sound you added");
        }
        let to = sound_name(to)?;
        if to == name {
            return Ok(to);
        }
        if self.sound_files().keys().any(|known| known != name && known.eq_ignore_ascii_case(&to)) {
            return refuse("another sound already has that name");
        }
        std::fs::rename(self.own_sounds().join(format!("{name}.mp3")), self.own_sounds().join(format!("{to}.mp3"))).map_err(failed)?;
        self.rechoose(|chosen| Some(if chosen == name { to.clone() } else { chosen.to_string() }))?;
        Ok(to)
    }

    /// Delete an MP3 the person added, and forget it wherever it was chosen.
    pub fn remove_sound(&self, name: &Value) -> Result<(), Refusal> {
        let name = name.as_str().unwrap_or("");
        if !self.own_sound_names().iter().any(|own| own == name) {
            return refuse("that is not a sound you added"); // only ever a file found in the sounds folder
        }
        std::fs::remove_file(self.own_sounds().join(format!("{name}.mp3"))).map_err(failed)?;
        if self.sound_files().contains_key(name) {
            return Ok(()); // a system sound of the same name now stands in for it
        }
        self.rechoose(|chosen| (chosen != name).then(|| chosen.to_string()))
    }

    // ---------- Claude Code's hooks ----------

    fn read_settings(&self) -> Result<Pilot, Refusal> {
        let text = match std::fs::read_to_string(&self.settings_file) {
            Ok(text) => text,
            Err(problem) if problem.kind() == std::io::ErrorKind::NotFound => return Ok(Pilot::new()),
            // a file that exists but cannot be read must not be replaced by one holding only our hooks
            Err(problem) => return Err(failed(format!("Claude Code's settings file could not be read ({problem}), so it was left alone"))),
        };
        match serde_json::from_str::<Value>(&text) {
            Ok(Value::Object(settings)) => Ok(settings),
            Ok(_) => Err(failed("Claude Code's settings file has an unexpected shape, so nothing was changed")),
            Err(_) => Err(failed("Claude Code's settings file is not valid JSON, so nothing was changed")),
        }
    }

    pub fn hooks_installed(&self) -> bool {
        self.read_settings().is_ok_and(|settings| {
            settings
                .get("hooks")
                .and_then(Value::as_object)
                .is_some_and(|hooks| hooks.values().filter_map(Value::as_array).flatten().any(is_ours))
        })
    }

    /// Are the hooks in Claude Code's settings exactly the ones this version would add? False after an
    /// update that reports something new, until the person connects again.
    pub fn hooks_current(&self) -> bool {
        self.read_settings().is_ok_and(|settings| {
            let hooks = settings.get("hooks").and_then(Value::as_object);
            claude_hooks(self.port).iter().all(|(event, ours)| {
                hooks.and_then(|hooks| hooks.get(*event)).and_then(Value::as_array).is_some_and(|groups| groups.contains(ours))
            })
        })
    }

    pub fn set_hooks(&self, install: bool) -> Result<(), Refusal> {
        let merged = merge_hooks(self.read_settings()?, self.port, install).map_err(failed)?;
        // The file may be a symlink into a dotfiles repo; keep the link.
        let target = self.settings_file.canonicalize().unwrap_or(self.settings_file.clone());
        let beside = |ending: &str| PathBuf::from(format!("{}{ending}", target.display()));
        if let Some(folder) = target.parent() {
            std::fs::create_dir_all(folder).map_err(failed)?;
        }
        if target.exists() && !beside(".before-lightbridge").exists() {
            std::fs::copy(&target, beside(".before-lightbridge")).map_err(failed)?;
        }
        let text = serde_json::to_string_pretty(&Value::Object(merged)).map_err(failed)?;
        std::fs::write(beside(".lightbridge-tmp"), text + "\n").map_err(failed)?;
        if let Ok(was) = std::fs::metadata(&target) {
            // the file can hold API keys: if its owner closed it to other users, it stays closed
            let _ = std::fs::set_permissions(beside(".lightbridge-tmp"), was.permissions());
        }
        // all or nothing: a crash must not leave half a settings file
        std::fs::rename(beside(".lightbridge-tmp"), &target).map_err(failed)
    }

    // ---------- start at login ----------

    pub fn set_autostart(&self, enable: bool) -> Result<(), Refusal> {
        if !cfg!(target_os = "macos") {
            return Err(failed("starting at login is only built for macOS so far"));
        }
        if !enable {
            let _ = std::fs::remove_file(&self.login_file); // turning it off twice is fine
            return Ok(());
        }
        let xml = |text: String| text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        let program = std::env::current_exe().map_err(failed)?.display().to_string();
        if program.contains("/AppTranslocation/") {
            // macOS runs an unsigned app from Downloads or its disk image out of a temporary copy that is gone after a restart
            return Err(failed("move LightBridge into your Applications folder and open it from there first"));
        }
        let program = xml(program);
        let home = xml(self.home.display().to_string());
        // KeepAlive restarts it after a crash, not after "already running" or a normal quit.
        // LIGHTBRIDGE_AT_LOGIN lets the desktop app start without putting its window in front.
        let job = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>Label</key>
	<string>local.lightbridge</string>
	<key>ProgramArguments</key>
	<array>
		<string>{program}</string>
	</array>
	<key>EnvironmentVariables</key>
	<dict>
		<key>LIGHTBRIDGE_HOME</key>
		<string>{home}</string>
		<key>LIGHTBRIDGE_AT_LOGIN</key>
		<string>1</string>
	</dict>
	<key>RunAtLoad</key>
	<true/>
	<key>KeepAlive</key>
	<dict>
		<key>SuccessfulExit</key>
		<false/>
	</dict>
</dict>
</plist>
"#
        );
        if let Some(folder) = self.login_file.parent() {
            std::fs::create_dir_all(folder).map_err(failed)?;
        }
        std::fs::write(&self.login_file, job).map_err(failed)
    }

    // ---------- what the page shows ----------

    pub fn setup_state(self: &Arc<Self>) -> Value {
        let (now, cfg) = (now(), self.cfg());
        let hex = |state, project: &str| {
            let (r, g, b) = color_for(state, project, &cfg);
            format!("#{r:02X}{g:02X}{b:02X}")
        };
        let (winner, sessions) = {
            let mut board = self.board.lock().unwrap();
            let winner = board.aggregate(now, &cfg);
            let Board { sessions, info, .. } = &mut *board;
            let sessions: Vec<Value> = sessions
                .iter()
                .filter_map(|(key, (state, t))| {
                    let info = info.get(key)?;
                    Some(json!({
                        "project": key.0,
                        "session_id": key.1,
                        "state": state.name(),
                        "age_seconds": (now - t).round(),
                        "color": hex(*state, &key.0),
                        "agent": info.agent,
                        "tool": info.tool,
                        "calls": info.calls,
                        "task": info.task,
                        "subs": info.subs.iter().map(|sub| json!({
                            "id": sub.id,
                            "kind": sub.kind,
                            "running": sub.ended.is_none(),
                            "seconds": (sub.ended.unwrap_or(now) - sub.started).round(),
                        })).collect::<Vec<_>>(),
                        "running_seconds": (now - info.started).round(),
                    }))
                })
                .collect();
            (winner, sessions)
        };
        let showing = winner.map(|(state, project, since)| {
            json!({
                "state": state.name(),
                "color": hex(state, &project),
                "flashing": state == State::NeedsPermission && now - since < cfg.flash_seconds,
                "project": project,
            })
        });
        json!({
            "config": {
                "bulb_ip": cfg.bulb_ip,
                "bulb_mac": cfg.bulb_mac,
                "colors": cfg.colors,
                "sounds": cfg.sounds,
                "project_sounds": cfg.project_sounds,
                "session_ttl_seconds": cfg.session_ttl_seconds,
                "permission_ttl_seconds": cfg.permission_ttl_seconds,
                "finished_hold_seconds": cfg.finished_hold_seconds,
                "flash_seconds": cfg.flash_seconds,
                "has_signing_key": cfg.signing_key.is_some(), // the key itself never leaves this program
            },
            "sound_names": self.offered_sounds(&cfg),
            "own_sounds": self.own_sound_names(),
            "bulb": self.bulb_status(),
            "hooks_installed": self.hooks_installed(),
            "hooks_current": self.hooks_current(),
            "autostart": self.login_file.exists(),
            "can_autostart": cfg!(target_os = "macos"),
            "config_problem": self.config_problem,
            "sessions": sessions,
            "showing": showing,
        })
    }

    fn page_file(&self, name: &str) -> Reply {
        let web = self.page.canonicalize().unwrap_or(self.page.clone());
        // nothing outside the built page is served
        let file = web.join(name).canonicalize().ok().filter(|file| file.starts_with(&web) && file.is_file());
        let Some(bytes) = file.as_ref().and_then(|file| std::fs::read(file).ok()) else {
            return Reply::Json(404, json!({"error": "not found"}));
        };
        let kind = match file.as_ref().and_then(|f| f.extension()).and_then(|e| e.to_str()).unwrap_or("") {
            "html" => "text/html; charset=utf-8",
            "js" => "text/javascript",
            "css" => "text/css",
            "svg" => "image/svg+xml",
            "png" => "image/png",
            "webp" => "image/webp",
            "json" => "application/json",
            "woff2" => "font/woff2",
            _ => "application/octet-stream",
        };
        Reply::File(bytes, kind)
    }

    /// Answer one request. `json` says whether it came with `Content-Type: application/json`.
    pub fn handle(self: &Arc<Self>, method: &str, url: &str, json: bool, body: &[u8]) -> Reply {
        let (path, query) = url.split_once('?').unwrap_or((url, ""));
        let done = |result: Result<Reply, Refusal>| result.unwrap_or_else(|(status, error)| Reply::Json(status, json!({"error": error})));
        match (method, path) {
            ("GET", "/") => self.page_file("index.html"),
            ("GET", _) if path.starts_with("/assets/") => self.page_file(&path[1..]),
            ("GET", "/setup") => Reply::Json(200, self.setup_state()),
            ("GET", "/status") => Reply::Json(200, self.setup_state()["sessions"].take()),
            ("POST", "/event") => done(self.event(query, body)),
            (
                "POST",
                "/config" | "/bulb" | "/flash" | "/sound" | "/sound-file" | "/sound-remove" | "/sound-rename" | "/hooks" | "/autostart",
            ) => {
                // Browsers cannot send this content type cross-site without a preflight we never answer,
                // so no web page can change settings, hooks or the login item.
                if !json {
                    return Reply::Json(403, json!({"error": "Content-Type must be application/json"}));
                }
                let body = match serde_json::from_slice::<Value>(if body.is_empty() { b"{}" } else { body }) {
                    Ok(Value::Object(body)) => body,
                    Ok(_) => return Reply::Json(400, json!({"error": "body must be a JSON object"})),
                    Err(_) => return Reply::Json(400, json!({"error": "body is not JSON"})),
                };
                done(self.act(path, body))
            }
            _ => Reply::Json(404, json!({"error": "not found"})),
        }
    }

    fn event(&self, query: &str, body: &[u8]) -> Result<Reply, Refusal> {
        let (key, state, event) = parse_event(query, body).map_err(|why| (400, why.to_string()))?;
        let project = key.0.clone();
        let changed = self.board.lock().unwrap().record(key, state, &event, now());
        if let (true, Some(state)) = (changed, state) {
            if let Some(name) = sound_for(state, &project, &self.cfg()) {
                self.play(name);
            }
        }
        Ok(Reply::Empty)
    }

    fn act(&self, path: &str, body: Pilot) -> Result<Reply, Refusal> {
        let field = |name: &str| body.get(name).unwrap_or(&Value::Null);
        let named = |name: String| Reply::Json(200, json!({"name": name}));
        match path {
            "/config" => {
                if let Some(problem) = self.config_error(&body) {
                    return refuse(problem);
                }
                let bulb_changed = ["bulb_mac", "bulb_ip", "signing_key"].iter().any(|key| body.contains_key(*key));
                if bulb_changed {
                    self.give_back(); // or the lamp would keep driving the old bulb until every session went quiet
                }
                self.save_config(body)?;
                if bulb_changed {
                    self.check_bulb(); // so the page shows the newly chosen bulb straight away
                }
            }
            "/bulb" => return Ok(Reply::Json(200, self.find_bulbs())),
            "/flash" => match field("ip").as_str().filter(|ip| self.seen.lock().unwrap().contains_key(*ip)) {
                Some(ip) => self.flash(ip),
                None => return refuse("search for bulbs first, then flash one of those found"),
            },
            "/sound" => self.play(field("name").as_str().unwrap_or("")),
            "/sound-file" => return self.add_sound(field("name"), field("data")).map(named),
            "/sound-rename" => return self.rename_sound(field("name"), field("to")).map(named),
            "/sound-remove" => self.remove_sound(field("name"))?,
            "/hooks" => self.set_hooks(field("install") == &Value::Bool(true))?,
            "/autostart" => self.set_autostart(field("enable") == &Value::Bool(true))?,
            _ => unreachable!("handle() only passes the paths above"),
        }
        Ok(Reply::Empty)
    }
}

fn claude_hooks(port: u16) -> Vec<(&'static str, Value)> {
    HOOK_EVENTS
        .iter()
        .map(|(event, state)| {
            let command = format!("curl -s -m 1 -o /dev/null --data-binary @- 'http://127.0.0.1:{port}{HOOK_TAG}{state}' || true");
            let mut group = pilot(json!({"hooks": [{"type": "command", "async": true, "command": command}]}));
            if *event == "Notification" {
                group.insert("matcher".into(), json!("permission_prompt"));
            }
            (*event, Value::Object(group))
        })
        .collect()
}

fn is_ours(group: &Value) -> bool {
    let handlers = group.get("hooks").and_then(Value::as_array);
    handlers.is_some_and(|handlers| handlers.iter().any(|h| h.get("command").and_then(Value::as_str).is_some_and(|c| c.contains(HOOK_TAG))))
}

/// Claude Code settings with our hooks added or removed. Everyone else's hooks are left alone.
pub fn merge_hooks(mut settings: Pilot, port: u16, install: bool) -> Result<Pilot, &'static str> {
    let unexpected = "the hooks section of Claude Code's settings has an unexpected shape, so nothing was changed";
    let mut hooks = Pilot::new();
    match settings.remove("hooks") {
        None => {}
        Some(Value::Object(theirs)) => {
            for (event, groups) in theirs {
                let Value::Array(groups) = groups else {
                    return Err(unexpected);
                };
                let kept: Vec<Value> = groups.into_iter().filter(|group| !is_ours(group)).collect();
                if !kept.is_empty() {
                    hooks.insert(event, Value::Array(kept));
                }
            }
        }
        Some(_) => return Err(unexpected),
    }
    if install {
        for (event, group) in claude_hooks(port) {
            if let Some(groups) = hooks.entry(event).or_insert(json!([])).as_array_mut() {
                groups.push(group);
            }
        }
    }
    if !hooks.is_empty() {
        settings.insert("hooks".into(), Value::Object(hooks));
    }
    Ok(settings)
}

/// Start LightBridge: the web server and the light loop, each on its own threads. Returns at once.
/// Fails when the port is taken, which almost always means another copy is already running.
/// `page` is where the built page is, when it is not in `web/dist` inside `home`.
pub fn serve(home: PathBuf, page: Option<PathBuf>, port: Option<u16>) -> Result<Arc<App>, String> {
    let mut app = App::new(home, port)?;
    if let Some(page) = page {
        app.page = page;
    }
    let app = Arc::new(app);
    let server =
        tiny_http::Server::http(("127.0.0.1", app.port)).map_err(|_| format!("LightBridge is already running on port {}", app.port))?;
    let server = Arc::new(server);
    let light = app.clone();
    std::thread::spawn(move || light.run());
    // A few workers: a bulb search takes seconds, and events must keep arriving meanwhile.
    for _ in 0..4 {
        let (app, server) = (app.clone(), server.clone());
        std::thread::spawn(move || {
            while let Ok(request) = server.recv() {
                answer(&app, request);
            }
        });
    }
    Ok(app)
}

fn answer(app: &Arc<App>, mut request: tiny_http::Request) {
    use std::io::Read;
    let header = |request: &tiny_http::Request, name: &'static str| {
        request.headers().iter().find(|h| h.field.equiv(name)).map(|h| h.value.to_string()).unwrap_or_default()
    };
    let host = header(&request, "Host");
    let json = header(&request, "Content-Type").split(';').next().is_some_and(|kind| kind.trim().eq_ignore_ascii_case("application/json"));
    let mut body = Vec::new();
    // Only requests that name this loopback server are served: blocks DNS-rebinding pages.
    let reply = if host != format!("127.0.0.1:{}", app.port) && host != format!("localhost:{}", app.port)
        || from_another_site(&header(&request, "Origin"))
    {
        Reply::Json(403, json!({"error": "loopback only"}))
    } else if request.body_length().unwrap_or(0) > MAX_BODY
        || request.as_reader().take(MAX_BODY as u64 + 1).read_to_end(&mut body).map_or(true, |size| size > MAX_BODY)
    {
        Reply::Json(413, json!({"error": "body too large"}))
    } else {
        let (method, url) = (request.method().to_string(), request.url().to_string());
        app.handle(&method, &url, json, &body)
    };
    let kind = |kind: &str| tiny_http::Header::from_bytes("Content-Type", kind).unwrap();
    let _ = match reply {
        Reply::Json(status, value) => request
            .respond(tiny_http::Response::from_string(value.to_string()).with_status_code(status).with_header(kind("application/json"))),
        Reply::Empty => request.respond(tiny_http::Response::empty(204)),
        Reply::File(bytes, mime) => request.respond(tiny_http::Response::from_data(bytes).with_header(kind(mime))),
    };
}

/// A browser names the page that made a request in `Origin`. Only pages served from this computer may call
/// LightBridge, so a website cannot post events to light the bulb. Hooks and curl send no `Origin`.
fn from_another_site(origin: &str) -> bool {
    !origin.is_empty()
        && !["http://127.0.0.1", "http://localhost"].iter().any(|own| origin == *own || origin.starts_with(&format!("{own}:")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::UdpSocket;

    /// An app in its own empty folder, with Claude Code's settings and the login item pointed inside it.
    fn app(name: &str) -> Arc<App> {
        let home = std::env::temp_dir().join(format!("lightbridge-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(&home).unwrap();
        // a bulb address where nothing answers, so no test searches the real network
        std::fs::write(home.join("config.json"), r#"{"bulb_ip": "127.0.0.1", "wiz_port": 9, "sounds": {}}"#).unwrap();
        let mut app = App::new(home.clone(), Some(8765)).unwrap();
        app.settings_file = home.join(".claude/settings.json");
        app.login_file = home.join("LaunchAgents/local.lightbridge.plist");
        Arc::new(app)
    }

    fn object(value: Value) -> Pilot {
        pilot(value)
    }

    #[test]
    fn config_error() {
        let app = app("config");
        let ok = |value| app.config_error(&object(value)).is_none();
        assert!(ok(json!({"colors": {"/a": "#ABCDEF"}, "bulb_ip": "192.168.1.5", "flash_seconds": 0})));
        assert!(ok(json!({"bulb_ip": null, "bulb_mac": null})));
        assert!(ok(json!({"bulb_mac": "a8bb50d1e2f3"})));
        assert!(ok(json!({"signing_key": "00112233445566778899aabbccddeeff"})));
        assert!(ok(json!({"sounds": {}, "project_sounds": {"/repo": {"finished": null}}})));
        for bad in [
            json!({"bulb_mac": "A8:BB:50:D1:E2:F3"}),
            json!({"colors": {"a": "#ABCDEF"}}),
            json!({"colors": {"/a": "red"}}),
            json!({"bulb_ip": "bulb.local"}),
            json!({"bulb_ip": 5}),
            json!({"flash_seconds": true}),
            json!({"flash_seconds": -1}),
            json!({"session_ttl_seconds": 5}),
            json!({"port": 9000}),
            json!({"signing_key": "not a key"}),
            json!({"sounds": {"finished": "../../bin/sh"}}),
            json!({"sounds": {"thinking": "Glass"}}),
            json!({"project_sounds": {"/repo": {"finished": "nope"}}}),
            json!({"project_sounds": {"repo": {}}}),
        ] {
            assert!(!ok(bad.clone()), "{bad}");
        }
    }

    #[test]
    fn settings_are_saved_beside_what_is_already_there() {
        let app = app("save");
        std::fs::write(app.home.join("config.json"), r#"{"bulb_ip": "10.0.0.9", "mine": 1}"#).unwrap();
        app.save_config(object(json!({"colors": {"/x": "#010203"}}))).unwrap();
        let saved: Value = serde_json::from_str(&std::fs::read_to_string(app.home.join("config.json")).unwrap()).unwrap();
        assert_eq!(saved, json!({"bulb_ip": "10.0.0.9", "mine": 1, "colors": {"/x": "#010203"}}));
        assert_eq!(color_for(State::Thinking, "/x", &app.cfg()), (1, 2, 3)); // applied at once
        std::fs::write(app.home.join("config.json"), "{ broken").unwrap();
        assert!(app.save_config(object(json!({"colors": {}}))).is_err());
        assert_eq!(std::fs::read_to_string(app.home.join("config.json")).unwrap(), "{ broken");
        // untouched
    }

    #[test]
    fn hooks_merge_keeps_other_hooks_and_is_repeatable() {
        let theirs = json!({"matcher": "Bash", "hooks": [{"type": "command", "command": "echo mine"}]});
        let settings = object(json!({"model": "x", "hooks": {"Stop": [theirs], "PreToolUse": [theirs]}}));
        let once = merge_hooks(settings.clone(), 8765, true).unwrap();
        assert_eq!(merge_hooks(once.clone(), 8765, true).unwrap(), once); // connecting twice adds nothing
        assert_eq!(once["hooks"]["Stop"][0], theirs);
        assert!(once["hooks"]["Stop"][1]["hooks"][0]["command"].as_str().unwrap().contains("state=finished"));
        assert_eq!(once["hooks"]["Notification"][0]["matcher"], "permission_prompt");
        assert_eq!(once["hooks"].as_object().unwrap().len(), HOOK_EVENTS.len() + 1); // ours, and their PreToolUse
        assert_eq!(merge_hooks(once, 8765, false).unwrap(), settings); // disconnecting restores the original exactly
        assert_eq!(merge_hooks(merge_hooks(Pilot::new(), 8765, true).unwrap(), 8765, false).unwrap(), Pilot::new());
        assert!(merge_hooks(object(json!({"hooks": []})), 8765, true).is_err());
    }

    #[test]
    fn set_hooks_backs_up_and_refuses_broken_settings() {
        let app = app("hooks");
        assert!(!app.hooks_installed());
        app.set_hooks(true).unwrap(); // no settings file yet
        assert!(app.hooks_installed() && app.hooks_current());
        // hooks from an older version, which did not report helpers: connected, but due an update
        let old = merge_hooks(Pilot::new(), 8765, true).unwrap().to_owned();
        let mut old = Value::Object(old);
        old["hooks"].as_object_mut().unwrap().remove("SubagentStart");
        std::fs::write(&app.settings_file, old.to_string()).unwrap();
        assert!(app.hooks_installed() && !app.hooks_current());
        app.set_hooks(true).unwrap();
        assert!(app.hooks_current());
        std::fs::remove_file(app.settings_file.canonicalize().unwrap().with_file_name("settings.json.before-lightbridge")).unwrap();
        std::fs::write(&app.settings_file, r#"{"model": "x"}"#).unwrap();
        app.set_hooks(true).unwrap();
        let backup = app.settings_file.canonicalize().unwrap().with_file_name("settings.json.before-lightbridge");
        assert_eq!(std::fs::read_to_string(backup).unwrap(), r#"{"model": "x"}"#);
        app.set_hooks(false).unwrap();
        assert_eq!(app.read_settings().unwrap(), object(json!({"model": "x"})));
        std::fs::write(&app.settings_file, "{ not json").unwrap();
        assert!(app.set_hooks(true).is_err());
        assert_eq!(std::fs::read_to_string(&app.settings_file).unwrap(), "{ not json");
        // untouched
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn autostart_writes_and_removes_login_item() {
        let app = app("login");
        app.set_autostart(true).unwrap();
        let job = std::fs::read_to_string(&app.login_file).unwrap();
        assert!(job.contains(&std::env::current_exe().unwrap().display().to_string()));
        assert!(job.contains(&format!("<string>{}</string>", app.home.display())));
        let check = Command::new("plutil").arg("-lint").arg(&app.login_file).output().unwrap();
        assert!(check.status.success(), "macOS rejects the login item: {}", String::from_utf8_lossy(&check.stdout));
        app.set_autostart(false).unwrap();
        app.set_autostart(false).unwrap(); // turning it off twice is fine
        assert!(!app.login_file.exists());
    }

    #[test]
    fn own_sounds_are_added_renamed_and_removed_wherever_chosen() {
        let app = app("sounds");
        let mp3 = json!(base64::engine::general_purpose::STANDARD.encode([b"ID3".as_slice(), &[0; 20]].concat()));
        assert_eq!(app.add_sound(&json!("../../My ding!.MP3"), &mp3).unwrap(), "My ding"); // nothing of the path survives
        assert_eq!(app.own_sound_names(), ["My ding"]);
        let listed = app.offered_sounds(&app.cfg());
        if cfg!(target_os = "macos") {
            assert!(
                listed.contains(&"My ding".to_string()) && listed.contains(&"Nudge".to_string()) && !listed.contains(&"Basso".to_string())
            );
            assert!(listed.len() <= OFFERED_SOUNDS.len() + 1);
        } else {
            assert!(listed.is_empty()); // nothing can play sounds here yet
        }
        assert!(!app.own_sound_names().contains(&"Nudge".to_string()));
        assert!(app.home.join("sounds/My ding.mp3").is_file());
        let encode = |bytes: &[u8]| json!(base64::engine::general_purpose::STANDARD.encode(bytes));
        let too_big = [b"ID3".as_slice(), &vec![0; MAX_SOUND]].concat();
        for (name, data) in [
            (json!("x"), encode(b"MZ not audio")),
            (json!("x"), json!("not base64!")),
            (json!("/"), mp3.clone()),
            (json!("x"), encode(&too_big)),
        ] {
            assert!(app.add_sound(&name, &data).is_err(), "{name}");
        }
        app.save_config(object(
            json!({"sounds": {"finished": "My ding"}, "project_sounds": {"/repo": {"finished": "My ding", "needs_permission": null}}}),
        ))
        .unwrap();
        assert_eq!(app.rename_sound(&json!("My ding"), &json!("../Done bell.mp3")).unwrap(), "Done bell");
        assert_eq!(app.own_sound_names(), ["Done bell"]);
        assert_eq!(app.cfg().sounds["finished"], "Done bell"); // still chosen, under its new name
        assert_eq!(app.cfg().project_sounds["/repo"]["finished"].as_deref(), Some("Done bell"));
        app.add_sound(&json!("Other"), &mp3).unwrap();
        for (name, to) in [("Done bell", "other"), ("Done bell", "!!"), ("Glass", "Mine"), ("../config", "x")] {
            assert!(app.rename_sound(&json!(name), &json!(to)).is_err(), "{name} -> {to}");
            // taken, empty, not yours
        }
        app.remove_sound(&json!("Done bell")).unwrap();
        assert!(app.cfg().sounds.is_empty());
        assert_eq!(app.cfg().project_sounds["/repo"], BTreeMap::from([("needs_permission".to_string(), None)])); // silence is kept
        for name in ["Done bell", "Glass", "../config"] {
            assert!(app.remove_sound(&json!(name)).is_err(), "{name}"); // gone, a system sound, a path
        }
        app.play("../../bin/sh"); // not a sound: nothing runs
    }

    #[test]
    fn a_broken_settings_file_is_reported_and_left_alone() {
        let home = app("broken").home.clone();
        std::fs::write(home.join("config.json"), "{ not json").unwrap();
        let app = App::new(home.clone(), Some(8765)).unwrap();
        assert!(app.config_problem.as_deref().is_some_and(|problem| problem.contains("config.json")));
        assert!(app.save_config(object(json!({"flash_seconds": 5}))).is_err());
        assert_eq!(std::fs::read_to_string(home.join("config.json")).unwrap(), "{ not json");
        // a file that is there but cannot be read as text (saved as UTF-16, say) is damaged too
        std::fs::write(home.join("config.json"), [0xFF, 0xFE, b'{', 0]).unwrap();
        let app = App::new(home.clone(), Some(8765)).unwrap();
        assert!(app.config_problem.is_some() && app.save_config(object(json!({"flash_seconds": 5}))).is_err());
        assert_eq!(std::fs::read(home.join("config.json")).unwrap(), [0xFF, 0xFE, b'{', 0]);
    }

    #[test]
    fn requests_are_routed_and_closed_to_other_sites() {
        let app = app("routes");
        std::fs::create_dir_all(app.home.join("web/dist/assets")).unwrap();
        std::fs::write(app.home.join("web/dist/index.html"), "<p>page</p>").unwrap();
        std::fs::write(app.home.join("secret.txt"), "no").unwrap();
        let status = |reply: Reply| match reply {
            Reply::Json(status, _) => status,
            Reply::Empty => 204,
            Reply::File(..) => 200,
        };
        assert_eq!(status(app.handle("GET", "/", false, b"")), 200);
        assert_eq!(status(app.handle("GET", "/assets/../../secret.txt", false, b"")), 404); // nothing outside the page
        assert_eq!(status(app.handle("GET", "/nope", false, b"")), 404);
        assert_eq!(status(app.handle("POST", "/config", false, br##"{"colors": {"/x": "#010203"}}"##)), 403); // a form post from another site
        assert_eq!(status(app.handle("POST", "/config", true, b"[1]")), 400);
        assert_eq!(status(app.handle("POST", "/config", true, br#"{"port": 1}"#)), 400);
        assert_eq!(status(app.handle("POST", "/config", true, br##"{"colors": {"/x": "#010203"}}"##)), 204);
        assert_eq!(status(app.handle("POST", "/flash", true, br#"{"ip": "10.1.2.3"}"#)), 400); // never searched for
        assert_eq!(
            status(app.handle(
                "POST",
                "/event?state=thinking&agent=claude",
                false,
                br#"{"cwd": "/x", "session_id": "s", "tool_name": "Edit"}"#
            )),
            204
        );
        let Reply::Json(200, state) = app.handle("GET", "/setup", false, b"") else { panic!("no setup state") };
        assert_eq!(state["showing"], json!({"state": "thinking", "project": "/x", "color": "#010203", "flashing": false}));
        assert_eq!(state["sessions"][0]["tool"], "Edit");
        app.handle(
            "POST",
            "/event?state=thinking&sub=start",
            false,
            br#"{"cwd": "/x", "session_id": "s", "agent_id": "a1", "agent_type": "Explore"}"#,
        );
        let Reply::Json(200, with_helper) = app.handle("GET", "/setup", false, b"") else { panic!("no setup state") };
        assert_eq!(with_helper["sessions"][0]["subs"], json!([{"id": "a1", "kind": "Explore", "running": true, "seconds": 0.0}]));
        assert_eq!(state["config"]["has_signing_key"], false);
        assert!(state["config"].get("signing_key").is_none()); // the key is never sent to the page
        assert_eq!(status(app.handle("POST", "/event", false, br#"{"project": "/x", "state": "dancing"}"#)), 400);
        assert!(!from_another_site("") && !from_another_site("http://127.0.0.1:8765") && !from_another_site("http://localhost:5173"));
        assert!(from_another_site("https://example.com") && from_another_site("http://127.0.0.1.example.com") && from_another_site("null"));
    }

    #[test]
    fn event_drives_fake_bulb_then_restores() {
        let bulb = UdpSocket::bind("127.0.0.1:0").unwrap();
        bulb.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        let app = app("bulb");
        let settings =
            json!({"bulb_ip": "127.0.0.1", "wiz_port": bulb.local_addr().unwrap().port(), "colors": {"/repo/a": "#102030"}, "sounds": {}});
        std::fs::write(app.home.join("config.json"), settings.to_string()).unwrap();
        *app.cfg.write().unwrap() = Config::load(&app.home.join("config.json")).unwrap();
        let light = app.clone();
        std::thread::spawn(move || light.run());

        let next_set_pilot = || loop {
            let mut data = [0u8; 2048];
            let (size, from) = bulb.recv_from(&mut data).expect("the bulb heard nothing");
            let message: Value = serde_json::from_slice(&data[..size]).unwrap();
            if message["method"] == "getPilot" {
                bulb.send_to(br#"{"result": {"state": true, "sceneId": 0, "temp": 2700, "dimming": 42}}"#, from).unwrap();
            } else {
                return message["params"].clone();
            }
        };
        // the shape a Claude Code hook sends: raw payload in the body, state in the URL
        app.handle("POST", "/event?state=needs_permission&agent=claude", false, br#"{"cwd": "/repo/a", "session_id": "s1"}"#);
        let first = next_set_pilot();
        assert_eq!((&first["r"], &first["g"], &first["b"]), (&json!(0x10), &json!(0x20), &json!(0x30)));
        app.handle("POST", "/event", false, br#"{"project": "/repo/a", "session_id": "s1", "state": "idle"}"#);
        let deadline = Instant::now() + Duration::from_secs(3);
        while next_set_pilot() != json!({"state": true, "temp": 2700, "dimming": 42}) {
            assert!(Instant::now() < deadline, "bulb was never restored");
        }
    }
}
