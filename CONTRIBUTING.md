# Contributing

Thanks for helping. The project is small on purpose, and the aim is to keep it that way.

## What helps most

1. **Reports from a real bulb.** Open a "Bulb report" issue: which bulb, whether it was found, whether it asked for a key, and whether each signal showed the right colour. Working reports help as much as broken ones.
2. **Support for another agent** (Codex, Gemini CLI and others). See [Adding an agent](#adding-an-agent).
3. **Windows.** The tests are run on Windows and a release builds an installer, but nobody has run it with a real bulb. Sounds and start at login are Mac-only so far.
4. **Bug fixes**, with a test that fails before the fix.

Open an issue before starting anything larger, so nobody builds something that won't be merged.

## Ground rules

- **Few dependencies.** The Rust program uses a handful of small crates. A new one needs a very good reason.
- **People who only use it never need Node.** The built page is committed in `web/dist`.
- **Local only.** No cloud calls, no telemetry, no accounts.
- **One bulb.** Multi-bulb setups, LED strips and other smart-home devices are out of scope.
- **Plain words in the page.** Someone who has never used a terminal should understand every label.

## Run it

```sh
git clone <the address of your fork>
cd <the folder it made>
cd daemon && cargo build --release && cd ..   # needs Rust, from https://rustup.rs
daemon/target/release/lightbridge open        # starts it and opens the setup page
```

You do not need a bulb to work on it. Without one, LightBridge keeps tracking sessions and the page still works. Send it an event by hand:

```sh
curl -X POST http://127.0.0.1:8765/event -d '{"project": "/tmp/demo", "state": "thinking"}'
curl http://127.0.0.1:8765/status
```

## Run the tests

```sh
cd daemon && cargo test && cargo fmt && cargo clippy --all-targets -- -D warnings
```

The tests start a simulated bulb on a local UDP port, so they need no hardware and no network. `cargo fmt` puts the code in the project's layout and `cargo clippy` is Rust's linter (once: `rustup component add rustfmt clippy`). All three must pass before you open a pull request; the same checks run on every pull request. After changing `desktop/`, run `cargo fmt` there too. The layout is set in `rustfmt.toml` in each folder (lines up to 140 wide). Pull requests also build the page (`npm ci && npm run build` in `web/`).

## Where things are

| File | What it holds |
| --- | --- |
| `daemon/src/lib.rs` | The session rules, the signals and the bulb protocol, as functions that take no hidden input. |
| `daemon/src/app.rs` | Everything that touches the computer: the HTTP server, settings, sounds, Claude Code's hooks, the login item. |
| `daemon/src/main.rs` | The command-line program. |
| `desktop/` | The desktop app (Tauri): a window and menu-bar icon, with the same program running inside it. The built page is packed into the app, and settings live in the person's own data folder. |
| `web/src/App.jsx` | The shell: which of the two views is showing, and the bar across the top of the dashboard. |
| `web/src/Dashboard.jsx` | The dashboard: the lamp, a card for every session, the wires and the bar along the bottom. |
| `web/src/Settings.jsx` | Settings: the list on the left and which section is open. |
| `web/src/settings/` | One file per section: `Bulb`, `Claude`, `Login`, `Projects`, `Timing`, `Sound`, `Look` (Appearance) and `Buy` (What to buy). |
| `web/src/Lamp.jsx` | The lamp character: plays the clip for a state and pours the project's colour into its light. |
| `web/src/lib.jsx` | What the views share: talking to LightBridge, the names of the states, the note beside a button, and the file chooser button. |
| `assets/llms/` | Each agent's mark, shown on its session cards and beside its name in Settings. |
| `assets/sounds/` | LightBridge's own sounds (Nudge, Done, Fah), built into the program. |
| `.github/workflows/` | `test.yml` checks every pull request; `release.yml` builds the downloads from a version tag. |
| `web/src/styles.css` | Page layout and the lamp. |
| `web/src/components/ui/` | Buttons, menus, dialogs and fields, copied unchanged from [Affect UI](https://www.affectui.com/components) (MIT). |
| `web/src/icons/` | The project's own icon set. Open `catalog.html` to see every icon. The page imports only `src/`. |
| `web/src/assets/lamp-*.webp` | The lamp character as short looping clips, one per state (working, needs-you, finished, off), each with a `-still` picture for people who ask for less motion. Every frame holds the lamp with its bulb dark and, beside it, only its light in white; the page pours the live colour into the light, so one clip serves every colour. Rendered in Blender for the brand library, which is kept outside this repository: do not edit by hand. |
| `web/src/assets/mark.svg`, `mark-180.png`, `favicon-*.svg`, `assets/banner.png` | Copied from the brand library: the tab icon, one tab icon per lamp state, and the README banner. The page swaps the tab icon to match the lamp. |
| `web/dist/` | The built page that LightBridge serves. Committed, so users need no Node. |
| `Start LightBridge.command` | The double-click launcher for macOS. |

Four functions in `daemon/src/lib.rs` hold the behaviour and take no hidden input, which makes them easy to test:

- `Board::aggregate` decides which session the bulb shows.
- `color_for` picks the colour.
- `frame` turns a state and a moment in time into a bulb command.
- `restore_params` turns the bulb's saved state back into a command.

Change behaviour there, and add a case to the matching test.

The setup buttons are backed by `merge_hooks` (Claude Code's settings), `set_autostart` (the login item) and `config_error` (what the page may save), in `daemon/src/app.rs`. The tests build their `App` with the `app()` helper, which points settings, the login item and `config.json` at a temporary folder and gives it a bulb address where nothing answers. Use it in new tests, so that running them never touches a contributor's real settings, network or bulb.

## Adding an agent

LightBridge does not care which agent is working. Anything that can make a web request can drive the lamp:

```sh
curl -X POST 'http://127.0.0.1:8765/event?agent=codex&state=thinking' -d '{"cwd": "/path/to/project", "session_id": "abc"}'
```

`state` is `thinking`, `needs_permission`, `finished` or `idle`. To give an agent the same one-button setup Claude Code has:

1. **Find its hooks.** List which of the agent's events mean "started working", "is asking permission", "finished" and "stopped". Open an issue with that list first if you are unsure; it is the part that needs the most care.
2. **Send the events.** `HOOK_EVENTS` and `merge_hooks` in `daemon/src/app.rs` show how Claude Code's are written into its settings file and removed again without touching anyone else's hooks. Do the same for the new agent, with a test built on the `app()` helper.
3. **Add its mark.** Put a white SVG in `assets/llms/` and add one line to `LOGOS` in `web/src/Dashboard.jsx`. An agent without a mark gets a plain dot. Use a mark only if its owner allows this kind of use.
4. **Add its section** to Settings, next to Claude Code, and a row to the README.

## Changing the page

You need Node 22 (20.19 or newer also works) for this part only.

```sh
daemon/target/release/lightbridge     # in one terminal, from the project folder
cd web
npm install
npm run dev                # in another; open the address it prints
```

The dev page reloads as you edit and talks to the LightBridge you started.

When you are done, run `npm run build` and commit `web/dist` together with your change (`git add -A web/dist`: every build renames its files). LightBridge serves that folder, so a change that is not built does not reach anyone. The desktop app packs the same folder, so rebuild it too if you are testing there.

- Use the components in `web/src/components/ui` for buttons, menus, dialogs and fields. Do not edit those files; see the README in that folder for how to update or add one. Only the free Affect UI components are used.
- Use the icons in `web/src/icons` (`import { PlugIcon } from "./icons/src"`). They are original drawings: do not paste in paths from an icon library. For a new icon, copy one of the files in `web/src/icons/src/icons/`, draw on the 24 grid with the same 1.75 line, and add it to `index.ts`.
- Keep it working with the keyboard alone and with reduced motion switched on. The page is made for a computer screen. Check both the dark and the light theme.
- The page has two views, Dashboard and Settings. Settings is a list of sections on the left (Set up, Preferences, Help) with one section open on the right. A new setting goes in the section it belongs to; add a section only for a new subject. Each section is its own file in `web/src/settings/`; a new section also needs a line in the list in `web/src/Settings.jsx`.
- The dashboard draws its wires to the lamp character's head: 74% of the way down a square drawing, with a radius of about 20% of its height. A replacement lamp drawing must keep that framing.
- No web fonts or other outside requests. The page must work with no internet.
- The page must explain itself. If someone needs the README or a terminal to finish a step, the step is not finished.
- Any new request that changes something must send `Content-Type: application/json`. The server refuses other writes so that no website can change a user's settings.

## Releasing

For maintainers. A release is a version tag; GitHub builds the downloads.

1. Set the new version in `desktop/tauri.conf.json` (and, to keep them in step, in `desktop/Cargo.toml` and `daemon/Cargo.toml`). Commit it.
2. Tag that commit and push the tag: `git tag v0.2.0 && git push origin v0.2.0`. The tag must be `v` plus the version, or the build stops.
3. The **release** workflow builds a disk image for Mac (Intel and Apple chips in one) and an installer for Windows, and attaches both to a **draft** release.
4. Open the draft under Releases, try both downloads, write what changed, and publish it.

The builds are not signed. Signing needs a paid Apple developer account and a Windows certificate; until then the README tells people how to open an unsigned app.

## Pull requests

- One change per pull request.
- Say what you changed and how you checked it. If you tested on a real bulb, say which one.
- Update `README.md` when behaviour or settings change.

## Reporting a bug

Use the **Bug** form when you open an issue; for a bulb that behaves oddly, the **Bulb report** form. Security problems go through [SECURITY.md](SECURITY.md), not a public issue. Everyone taking part follows the [code of conduct](CODE_OF_CONDUCT.md).

Include your operating system, the bulb model, the output of `curl http://127.0.0.1:8765/status`, and what the bulb did against what you expected.
