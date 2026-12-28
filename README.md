![LightBridge: a lamp that tells you when Claude needs you](assets/banner.png)

# LightBridge

**One colour bulb in your room that shows what your AI coding agents are doing.**

You start Claude Code on a task and go and do something else. LightBridge turns a lamp into the status light:

| The bulb | Means |
| --- | --- |
| Cyan, breathing slowly | Claude is working. Leave it alone. |
| Steady orange-red | Claude is waiting for your permission. Go and look. |
| Steady green for a few seconds | The work is done. |
| Back to how it was | Nothing is running. |

It runs entirely on your own computer and home Wi-Fi. No account, no cloud service, no subscription, and no other software to keep running.

**[See the lamp work on the website](https://princealikhan.github.io/lightbridge/)**, or **[download LightBridge](https://github.com/princealikhan/lightbridge/releases/latest)** for Mac or Windows.

**New here? Read [the guide](docs/guide.md):** every step from an empty desk to a working lamp, with pictures.

> **Status: early.** Everything is covered by tests that run against a simulated bulb, and the page has been checked in a browser. It has been run against one real bulb (Philips WiZ E27 colour, firmware 1.34.0, which needs the signing key). Other models and firmware are untested, and starting at login has not been confirmed on a real restart. Reports from real hardware are the most useful contribution right now. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Contents

- [What you need](#what-you-need)
- [Set it up](#set-it-up)
- [The page](#the-page)
- [Desktop app](#desktop-app)
- [How it decides what to show](#how-it-decides-what-to-show)
- [How it works](#how-it-works)
- [What it changes on your computer](#what-it-changes-on-your-computer)
- [Settings](#settings)
- [Using it with other agents](#using-it-with-other-agents)
- [Local API](#local-api)
- [Privacy and security](#privacy-and-security)
- [Troubleshooting](#troubleshooting)
- [Questions](#questions)
- [Removing it](#removing-it)
- [Working on LightBridge](#working-on-lightbridge)
- [Credits and licence](#credits-and-licence)

## What you need

| Item | Notes |
| --- | --- |
| **Philips WiZ colour smart bulb** | The box must say **WiZ**, **Wi-Fi** and **colour** (or multicolour). In India and Europe the screw base is E27. In the US it is sold as A19 with an E26 base. |
| **A lamp with a matching screw socket** | E27 (E26 in the US) is the wide screw-in kind. Many Indian holders are B22 (push and twist, two pins). If yours is, add a B22-to-E27 adapter. |
| Home Wi-Fi with a 2.4 GHz band | Nearly every router has one. |
| A Mac | Developed and tested on macOS. Download the app, or build it yourself with Rust (see below). Windows is new: the tests pass there and a release builds an installer, but nobody has run it with a real bulb yet. Sounds and start at login are Mac-only for now. |
| A phone | Only for the one-time bulb setup in the **WiZ Connected** app ([iPhone](https://apps.apple.com/app/id1587655962), [Android](https://play.google.com/store/apps/details?id=com.wizconnected.wiz2)). |
| Claude Code | The agent that reports to the bulb. Others can be added, see [below](#using-it-with-other-agents). |

Do **not** buy Philips **Hue** (it needs a separate hub and speaks a different protocol) or a white-only WiZ bulb (it cannot show colours).

You can install LightBridge and try everything on screen before the bulb arrives.

## Set it up

1. Download LightBridge from the [latest release](https://github.com/princealikhan/lightbridge/releases/latest): the `.dmg` for a Mac, the `-setup.exe` for Windows.
2. Open it. The app is not signed yet, so your computer asks once; [Desktop app](#desktop-app) shows the clicks.
3. It opens on **Settings**. Work down the three sections under **Set up** on the left.

### Building it yourself instead

1. Download this project and put its folder somewhere permanent. Avoid Documents, Desktop and Downloads, because macOS stops background programs from reading those.
2. Build it once: install Rust from [rustup.rs](https://rustup.rs), then run `cd daemon && cargo build --release` in a terminal.
3. **On a Mac:** double-click **Start LightBridge**. **On anything else:** run `daemon/target/release/lightbridge open` from the project folder.
4. A page opens in your browser on **Settings**. Work down the three sections under **Set up** on the left.

If the page does not open by itself, go to <http://127.0.0.1:8765/>.

| Section | What you do there |
| --- | --- |
| **Bulb** | Put the bulb on your Wi-Fi with the **WiZ Connected** phone app (the section lists the steps and links to the app), then press **Find my bulb**. There is nothing to type. If you own several WiZ bulbs it lists them, flashes the one you point at, and remembers your choice. Newer bulbs also need your home's key; see below. Once the bulb is connected, **Test the signals** plays each signal on the real bulb. Before that, **try the signals on screen** plays them on the page only. |
| **Claude Code** | One button adds LightBridge's hooks to Claude Code's settings. Open a new Claude Code session afterwards. |
| **Start at login** | One button makes LightBridge start by itself every time you log in. |

Each section shows its state beside its name, and the list says how many of the three are done. No bulb yet? **What to buy**, under Help, lists the parts and where to get them.

**When all three are done you never have to run anything again.** The page can stay closed; the bulb just works.

### If the page says "Bulb needs a key"

Newer WiZ bulbs (seen on firmware 1.34) answer when LightBridge looks for them but refuse every command that is not signed with a key belonging to your WiZ home. The **Bulb** section notices this and asks for the key. You get it once, as a small file from the WiZ app:

1. Open the **WiZ Connected** app on your phone. Update it first if it is old.
2. Go to **Settings**, then **Integrations**, then **Local Integrations**.
3. Create the export link. It works for 15 minutes.
4. Open that link on your computer. A file ending in `.json` lands in your Downloads folder.
5. On the LightBridge page, open **Settings**, then **Bulb**, press **Choose the key file** and pick it.

The section changes to "Connected". Press a button under **Test the signals** to see the real bulb respond.

You can paste the key instead: open the file in a text editor and copy the 32 characters after `udp_signing_key`.

The page reads the file in your browser and keeps only the key, in `config.json` on your computer. Delete the downloaded file afterwards: anyone on your Wi-Fi who has it can control your bulbs. One key covers every bulb in the same WiZ home.

## The page

![The LightBridge page](docs/images/dashboard.png)

The page has two views.

**Dashboard.** Made to be left open on a spare screen. The lamp hangs in the middle, showing exactly what your real bulb is showing. Every Claude Code session is a card wired to the lamp:

- the project and which agent is working on it;
- its state: thinking, waiting for your OK, or finished;
- the task: the first line of your latest prompt;
- what it is doing: the tool it last used, or the tool it is asking permission for;
- how long it has been running, and how many of its sub-agents are still running.

A pulse travels along the wire of a session that is working, and the session the lamp is showing is lit. The bottom edge counts sessions, sub-agents, how many are working or waiting for you, and tool calls.

**Sub-agents.** A session that has started sub-agents says so on its card ("2 of 3 sub-agents running"). Click the card and they fan out on the far side of the lamp, each with its kind, how long it has run, and whether it is running or done. The sessions on that side step aside while it is open. Click the card again, or press Esc, to close it. The list starts afresh with each new prompt.

**Settings.** Everything you set once, behind the Settings button. A list on the left, one section open on the right:

- **Set up: Bulb, Claude Code, Start at login.** The three things that must be right for the bulb to work, each with its state beside its name.
- **Projects.** By default every project glows cyan and alerts in orange-red. Give a project its own colour to tell them apart from across the room: choose **Add a project**, type the project's whole folder path (`/Users/you/Code/shop`, or `C:\Users\you\shop` on Windows) or pick one that is running now, and pick a colour. The project's colour is used for both thinking and the permission alert: thinking breathes, the alert holds steady. Changes save by themselves, and a new colour shows on the bulb for a few seconds. Each row shows the folder's name and whether it is running now. Folders inside a project use its colour. Finished is always green. Each row also has two sound menus, to give that project its own sounds or keep it silent.
- **Timing.** How long an alert flashes, how long green stays on, and how long LightBridge waits before it gives up on a project that has gone silent.
- **Sound.** The sound every project plays; a project can have its own, next to its colour. Choose a short sound for "needs permission" and for "finished", or none. It plays through whatever your computer is using for sound, including a Bluetooth speaker. Mac only. A new install plays LightBridge's own two sounds: **Nudge** when Claude needs permission and **Done** when it has finished. The menus list LightBridge's three sounds (Nudge, Done and Fah), six that come with macOS, your own, and any sound already chosen. **Your sounds** takes an MP3 (up to 2 MB), which is kept in the `sounds` folder inside the LightBridge folder. Each sound you added is listed there with **Play**, **Rename** and **Remove**.
- **Appearance.** Dark or light. The dashboard is always dark.
- **What to buy.** The two things to buy, to tick off as you get them, and where to buy the bulb: pick your country and it shows that country's shops. It guesses the country from your computer's time zone the first time.

![Settings, with the Sound section open](docs/images/settings-sound.png)

The first time, before Claude Code is connected, the page opens in Settings. After that it opens on the dashboard. The page is made for a computer screen.

## Desktop app

`desktop/` is LightBridge as a desktop app, built with [Tauri](https://tauri.app): a window and a menu-bar icon around the same page, with LightBridge running inside the app. On a Mac it runs on Intel and Apple-chip machines with macOS 11 or newer, and needs nothing else installed. A Windows installer is built too, but is untested.

- Closing the window only hides it. The lamp keeps working until you choose **Quit** from the menu-bar icon.
- When it starts at login it stays in the menu bar without opening a window. Choose **Open** from the menu-bar icon to see it.
- Settings and the sounds you add are kept in `~/Library/Application Support/LightBridge` (on Windows: `%APPDATA%\LightBridge`).
- The first time it looks for the bulb, macOS asks whether LightBridge may find devices on your local network. Choose **Allow**, or it cannot reach the bulb. You can change this later under System Settings, Privacy & Security, Local Network.
- If another copy of LightBridge is already running, the window shows that one.

**Downloading it.** The [Releases page](https://github.com/princealikhan/lightbridge/releases/latest) has a `.dmg` for Mac (Intel and Apple chips) and a `-setup.exe` for Windows. The Windows build is new and untested: reports are welcome.

**Opening a downloaded copy.** The builds are not signed, so the system objects the first time.

- **Mac:** the first time you open it, macOS says "LightBridge" Not Opened, because Apple could not verify it.
  1. Choose **Done**. Do not choose Move to Trash, even though it is the highlighted button.
  2. Open System Settings, Privacy & Security, and scroll down to Security.
  3. Next to "LightBridge was blocked to protect your Mac", choose **Open Anyway** and confirm with your password or Touch ID.
  4. Open LightBridge again and choose **Open**. It asks only this once.
- **Windows:** on the blue "Windows protected your PC" box, choose **More info**, then **Run anyway**.

To build the app and its disk image you need Rust (from [rustup.rs](https://rustup.rs)) and Node:

```
rustup target add x86_64-apple-darwin aarch64-apple-darwin
cd desktop
npx @tauri-apps/cli@2 build --target universal-apple-darwin
```

The app and `LightBridge_0.1.0_universal.dmg` land in `desktop/target/universal-apple-darwin/release/bundle/`.

## How it decides what to show

| State | Bulb | Default colour | Ends when |
| --- | --- | --- | --- |
| Needs permission | Steady, full brightness (can flash first, if you set it to) | `#FF3C00` | You answer the prompt (or 2 hours pass) |
| Thinking | Breathes: full brightness down to 30% and back, every 4 seconds | `#00D2FF` | Claude finishes, or 15 minutes pass with no activity |
| Finished | Steady, full brightness | `#00FF00` | 8 seconds pass |
| Idle | Back to how the bulb was before | | |

With several projects running at once there is still only one bulb, so:

1. **The most urgent state wins.** One project needing permission beats everything. A project that has just finished shows green for its few seconds even while others are thinking, then the bulb goes back to them.
2. **Between two projects in the same state, the most recent wins**, and the bulb uses its colour. A thinking project keeps the bulb for at least 10 seconds, so two busy projects do not swap its colour on every tool call.
3. **Nothing flickers between projects.** The bulb changes only when the winner changes.

**Bright enough to read from across the room.** A permission alert and finished hold a steady colour at full brightness. Thinking breathes slowly between full and 30% brightness, so you can tell it from an alert even when both use the same colour. If you would rather have an alert flash, set how long under Settings, **Timing**; it then holds steady after that, because a prompt can wait for an hour while you are out and a bulb flashing for an hour is a nuisance.

**Why thinking gives up.** If Claude Code crashes or is force-quit, it never says it has finished. Without a limit the bulb would stay cyan for ever. The limit restarts every time a tool finishes, so long tasks are not cut off as long as something happens every 15 minutes.

**Your bulb's own setting is kept.** Before LightBridge first changes the bulb it asks the bulb how it is set (on or off, colour, white temperature or scene, brightness) and puts exactly that back when no project is active. If the bulb could not be asked, it is switched off.

## How it works

```
Claude Code ──hook──▶ curl ──▶ LightBridge (127.0.0.1:8765) ──UDP──▶ WiZ bulb (port 38899)
                                     ▲
                                 your browser
```

**1. Claude Code reports events.** The **Claude Code** section adds one hook per event to `~/.claude/settings.json`. Each hook is a single `curl` that passes Claude Code's own event data (which includes the project folder and the session id) to LightBridge and names the state in the address:

```sh
curl -s -m 1 -o /dev/null --data-binary @- 'http://127.0.0.1:8765/event?agent=claude&state=thinking' || true
```

The hooks run in the background with a one-second limit and ignore failure, so Claude Code is never slowed down or blocked, whether or not LightBridge is running.

| Claude Code event | State sent |
| --- | --- |
| `UserPromptSubmit` (you sent a prompt) | thinking |
| `PostToolUse`, `PostToolUseFailure` (a tool finished) | thinking |
| `PermissionRequest` (Claude is asking) | needs_permission |
| `Notification` with `permission_prompt` (a backup, about six seconds later) | needs_permission |
| `Stop` (Claude finished its turn) | finished |
| `Interrupt` (you pressed Esc) | idle |
| `SessionEnd` | idle |
| `SubagentStart`, `SubagentStop` | no change: they only update the session's list of sub-agents |

**2. LightBridge keeps a small table** of project, session, state, last tool name, the first line of the latest prompt and the session's sub-agents, and works out the winner twenty times a second using the rules above. Nothing is written to disk except your settings.

**3. It drives the bulb** with the WiZ local protocol: small JSON messages over UDP to port 38899 on the bulb. There is no pairing and no password.

- `getPilot` reads the bulb's state, for the snapshot.
- `setPilot` sets colour and brightness.
- An alert and finished are sent at 100% brightness. **Thinking breathes:** 100% down to 30% and back every 4 seconds, in steps of 10.
- **A flashing alert**, if you turn it on, is two 150 ms pulses every 1.2 seconds, between 100% and 10% brightness (10% is the lowest a WiZ bulb goes).
- A frame is sent whenever it changes, and the current one is re-sent every two seconds, because UDP does not confirm delivery.

**4. It finds the bulb by itself** by asking every address on your local network and taking the first bulb that answers, or the one you chose. A chosen bulb is remembered by its hardware id, not its address. LightBridge looks again whenever the bulb stops answering, so a new address from your router does not break anything.

The program is written in Rust and lives in `daemon/`: `src/lib.rs` holds the rules and the bulb protocol, `src/app.rs` the web server and everything that touches your computer. The page is a small React app that ships already built.

## What it changes on your computer

Nothing outside its own folder, unless you press a button that says so.

| Change | When | Undo |
| --- | --- | --- |
| `config.json` in the LightBridge folder (the desktop app: in `~/Library/Application Support/LightBridge`) | When you save anything on the page | Delete the file |
| Hooks added to `~/.claude/settings.json` | Settings, **Claude Code**, **Connect Claude Code** | **Disconnect Claude Code** in the same section |
| `~/.claude/settings.json.before-lightbridge` | The first time you connect Claude Code: a copy of your settings as they were | Delete it when you no longer want it |
| `~/Library/LaunchAgents/local.lightbridge.plist` | Settings, **Start at login**, **Start with my Mac** | **Stop starting with my Mac** in the same section |
| `built-in-sounds/` in the LightBridge folder | Every start: LightBridge's own three sounds | Delete it; it comes back at the next start |

Connecting leaves every hook you already had in place, and disconnecting removes only LightBridge's own. If your settings file cannot be read as JSON, LightBridge refuses to touch it and says so.

If `config.json` is damaged (for example by a hand edit), LightBridge still starts: it uses its defaults, shows a banner at the top of the page, and saves nothing until you mend or delete the file and start it again.

## Settings

Settings live in `config.json` in the LightBridge folder. The page writes it for you. Only `port`, `permission_ttl_seconds` and `bulb_ip` need editing by hand. Every key is optional; a key you leave out takes its default.

```json
{
  "bulb_ip": null,
  "signing_key": null,
  "bulb_mac": null,
  "port": 8765,
  "session_ttl_seconds": 900,
  "permission_ttl_seconds": 7200,
  "finished_hold_seconds": 8,
  "flash_seconds": 0,
  "colors": { "/Users/you/Code/shop": "#B45CFF" },
  "sounds": { "needs_permission": "Glass", "finished": "Hero" },
  "project_sounds": { "/Users/you/Code/shop": { "finished": "Ping" } }
}
```

| Key | Default | Meaning |
| --- | --- | --- |
| `bulb_ip` | `null` | A fixed address for the bulb. Leave it `null`; only needed on a network the search cannot cover. |
| `signing_key` | `null` | Your WiZ home's key, which newer bulbs demand before they obey. The Bulb section sets it; see [the key steps](#if-the-page-says-bulb-needs-a-key). |
| `bulb_mac` | `null` | Which bulb to use when several answer: its 12-character hardware id. The Bulb section sets it when you choose a bulb. |
| `port` | `8765` | Local port. After changing it, restart LightBridge and press **Connect Claude Code** again. |
| `session_ttl_seconds` | `900` | How long a silent "thinking" project is kept. Allowed: 30 to 86400. |
| `permission_ttl_seconds` | `7200` | The same guard for a permission prompt nobody answered. Allowed: 60 to 604800. |
| `finished_hold_seconds` | `8` | How long green stays on. Allowed: 0 to 600. |
| `flash_seconds` | `0` | How long an alert flashes before it holds steady. `0` means it never flashes: every signal stays at full brightness. Allowed: 0 to 3600. |
| `colors` | `{}` | A colour per project folder, as `#RRGGBB`. Folders are whole paths; Windows paths such as `C:\\Users\\you\\shop` work too. Matched by folder: the deepest listed folder that contains the project wins. |
| `sounds` | `{"needs_permission": "Nudge", "finished": "Done"}` | A sound per signal (`needs_permission` and `finished`): one of LightBridge's own (Nudge, Done, Fah), a macOS system sound, or one you added. Leave a signal out for silence; `"sounds": {}` silences both. |
| `project_sounds` | `{}` | A project folder's own sounds, matched like `colors`. Per signal: a sound name, `null` for silence, or leave it out to use `sounds`. |

Restart LightBridge after editing the file by hand. The default colours are in `default_color`, near the top of `daemon/src/lib.rs`.

## Using it with other agents

Anything that can make an HTTP request can drive the bulb:

```sh
curl -X POST http://127.0.0.1:8765/event \
  -d '{"project": "/path/to/repo", "session_id": "abc", "agent": "codex", "state": "thinking"}'
```

`state` is `thinking`, `needs_permission`, `finished` or `idle`. `project` (or `cwd`) is required and is normally the repo folder. `session_id` is optional and lets two sessions in the same folder be tracked separately. `agent` is free text.

Call it from whatever hooks your agent offers: when work starts, when it asks for approval, when it finishes. Only Claude Code has one-button setup so far. Support for other agents is a welcome contribution.

## Local API

All on `http://127.0.0.1:8765`. Requests that change anything other than `/event` must send `Content-Type: application/json`.

| Method and path | Body | Does |
| --- | --- | --- |
| `POST /event` | `{project or cwd, state, session_id?, agent?, tool?}`; any of them may be in the query string instead | Records a state for a project. `204` on success. |
| `GET /status` | | The projects being tracked: `project`, `session_id`, `state`, `age_seconds`, `color`, `agent`, `tool`, `calls`, `task`, `subs` and `running_seconds`. |
| `GET /setup` | | Everything the page shows: settings, bulb status, whether Claude Code is connected, whether it starts at login, tracked projects, what the bulb is showing, the sounds on offer, and `config_problem` when `config.json` is damaged. |
| `POST /config` | Any of the settings above except `port` | Validates, saves to `config.json` and applies at once. |
| `POST /bulb` | `{}` | Looks for bulbs now. Returns `{ip, answering, writes, bulbs}`; `writes` is `ok`, `needs_key` or `wrong_key`. |
| `POST /flash` | `{"ip": "..."}` | Blinks one of the bulbs the last search found, then puts it back. |
| `POST /sound` | `{"name": "..."}` | Plays a sound, to try it. macOS only. |
| `POST /sound-file`, `/sound-rename`, `/sound-remove` | `{name, data}`, `{name, to}`, `{name}` | Adds an MP3 (base64 in `data`), renames one, or deletes one of your own sounds. |
| `POST /hooks` | `{"install": true or false}` | Connects or disconnects Claude Code. |
| `POST /autostart` | `{"enable": true or false}` | Adds or removes the login item. macOS only. |
| `GET /` | | The page. |

Command line:

```sh
# run these from the project folder, or set LIGHTBRIDGE_HOME to it
daemon/target/release/lightbridge            # run it
daemon/target/release/lightbridge open       # run it (if it is not running already) and open the page
daemon/target/release/lightbridge discover   # print the address of your chosen bulb, or of the first WiZ bulb that answers
```

## Privacy and security

- **Nothing leaves your network.** LightBridge makes no internet requests, has no telemetry and loads no web fonts or scripts from outside.
- **It keeps very little.** The hooks hand over Claude Code's event data, but LightBridge keeps only the project folder, the session id, the state, the name of the last tool (such as `Edit` or `Bash`), a count of tool calls, the first line of your latest prompt (cut to 80 characters, to label the card) the agent's name, and the kind and id of each sub-agent. All of it is held in memory and gone when LightBridge stops; none of it is written to disk or logged. The rest of your prompts, code, commands, file names and tool output are not kept at all.
- **Only your computer can talk to it.** It listens on `127.0.0.1` and rejects requests that do not address it as `127.0.0.1` or `localhost`, and any request a browser sends from another site's page, so a website you visit cannot reach it by pointing a domain at your machine. Requests that change settings must be JSON, which browsers will not send across sites without permission that LightBridge never gives.
- **The bulb itself has no lock.** The WiZ local protocol has no password: anyone on your Wi-Fi can already control a WiZ bulb. LightBridge does not change that either way.

## Troubleshooting

**The page says "No bulb found".**
Check, in this order: the bulb is switched on at the wall; the WiZ app can control it; the computer is on the same Wi-Fi as the bulb, not a guest network; and in the WiZ app, local communication is allowed (it is, unless you turned it off). On macOS, allow your terminal or LightBridge under System Settings, Privacy & Security, Local Network. Then press **Find my bulb** in the Bulb section.

**The page says "Bulb needs a key".**
The bulb was found but will not take commands without your home's key. Follow [the key steps](#if-the-page-says-bulb-needs-a-key).

**The bulb worked and then stopped, and the page says "Bulb needs a key" again.**
The key belongs to one WiZ home. If you moved the bulb to another home in the app, or set the home up again, export the file again and choose it in the Bulb section.

**The page lamp changes but the real bulb does not.**
The page lamp works without a bulb. Look at the top right of the page: if it does not say the bulb is connected, see above. If you own several WiZ bulbs, LightBridge may have picked another one; press **Look again** under **Using a different bulb?** in the Bulb section and choose the right one.

**Nothing happens when Claude Code works.**
Look at the dashboard. If no card appears, Claude Code is not connected (Settings, Claude Code), or the session was started before you connected it. Open a new session.

**The bulb stays cyan after I pressed Esc.**
LightBridge clears the project on Claude Code's interrupt event. If your version of Claude Code does not send it, the bulb clears on your next prompt or after the silent limit under Timing.

**The bulb went back to cyan while a permission prompt was still open.**
When Claude runs several tools at once, one finishing can report "thinking" while another is still waiting for you. The backup notification restores the alert a few seconds later.

**The page says "Your settings file is damaged".**
`config.json` could not be read, so LightBridge is running on its defaults and will not save changes. The banner says what is wrong. Mend the file, or delete it to start afresh, then start LightBridge again.

**It does not start at login.**
Keep the folder outside Documents, Desktop and Downloads. If you move the folder, turn Start at login off and on again, because the login item remembers where the program was.

**The page says LightBridge is not running.**
Double-click **Start LightBridge** again. If it says it is already running, another copy has the port; the page it opens is that copy's.

## Questions

**Do I have to keep the page open?** No. The page is only for setup and settings.

**Do I have to start it every day?** Not once Start at login is on, on a Mac. On other systems, start it after each restart.

**Does it work with more than one project at once?** Yes, that is what the priority rules are for.

**Can I use the lamp as a normal lamp?** Yes. LightBridge only takes it over while something is running, and puts it back afterwards. If you change the bulb yourself while LightBridge has it, your change is overwritten.

**Does it work with other bulbs?** Any bulb that speaks the WiZ local protocol should work, including WiZ bulbs sold under other names. Hue, Tuya and Bluetooth-only bulbs do not.

**Does it need the WiZ app or cloud after setup?** No. The app is needed once, to put the bulb on your Wi-Fi.

**Does it slow Claude Code down?** No. The hooks run in the background and give up after one second.

## Removing it

1. On the page, open Settings, **Start at login**, and choose **Stop starting with my Mac**.
2. Open **Claude Code** and choose **Disconnect Claude Code**.
3. Close LightBridge and delete its folder.
4. Optionally delete `~/.claude/settings.json.before-lightbridge`.

## Working on LightBridge

```sh
cd daemon && cargo test    # the tests: no bulb and no network needed
cargo fmt && cargo clippy --all-targets -- -D warnings   # layout and linter; both must pass
```

| Path | What it holds |
| --- | --- |
| `daemon/` | The program, in Rust. `src/lib.rs`: rules, signals, bulb protocol. `src/app.rs`: web server, settings, sounds, setup actions. `src/main.rs`: the command-line program. The tests sit at the bottom of each file and include a simulated bulb. |
| `desktop/` | The desktop app: a window and menu-bar icon around the same program. |
| `web/` | The page (React and Vite). `src/Dashboard.jsx` and `src/Settings.jsx` are the two views, with one file per settings section in `src/settings/`. `web/dist` is the built page that LightBridge serves. |
| `web/src/icons/` | The project's own icon set. |
| `assets/` | The banner, the agents' marks (`llms/`) and LightBridge's own sounds (`sounds/`). |
| `docs/` | [The guide](docs/guide.md) and its pictures. |

[CONTRIBUTING.md](CONTRIBUTING.md) has the details, the ground rules and what help is most wanted.

Out of scope on purpose: more than one bulb, LED strips, other smart-home devices, mobile apps and anything that needs a cloud service.

## Credits and licence

- Interface components from [Affect UI](https://www.affectui.com/components) (MIT).
- The website (`docs/index.html`) is set in [Outfit](https://github.com/Outfitio/Outfit-Fonts), under the SIL Open Font License; its licence is beside the font files in `docs/site/fonts/`.
- The Claude mark on session cards and beside "Claude Code" in Settings (`assets/llms/`) is a trademark of Anthropic, shown only to say which agent a session belongs to. It is not covered by this project's licence.
- The sounds Nudge, Done and Fah were made for this project.
- Icons drawn for this project. The lamp character, app icon and banner come from the LightBridge brand library, drawn with VectorCraft.
- Inspired by room-level status lights such as AC Bridge and by SidePulse's way of ranking several agents at once.

LightBridge is released under the [MIT licence](LICENSE).
