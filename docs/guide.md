# The LightBridge guide

LightBridge turns one colour bulb into a status light for Claude Code. This guide takes you from an empty desk to a working lamp, then shows you every screen.

It takes about fifteen minutes. You can do everything on screen before your bulb arrives.

![The dashboard with three sessions running](images/dashboard.png)

## Contents

1. [What the lamp tells you](#1-what-the-lamp-tells-you)
2. [What you need](#2-what-you-need)
3. [Install and open LightBridge](#3-install-and-open-lightbridge)
4. [Set up the bulb](#4-set-up-the-bulb)
5. [Connect Claude Code](#5-connect-claude-code)
6. [Start at login](#6-start-at-login)
7. [The dashboard](#7-the-dashboard)
8. [Give a project its own colour and sounds](#8-give-a-project-its-own-colour-and-sounds)
9. [Timing](#9-timing)
10. [Sound](#10-sound)
11. [Appearance](#11-appearance)
12. [When something is wrong](#12-when-something-is-wrong)
13. [Removing LightBridge](#13-removing-lightbridge)

## 1. What the lamp tells you

You give Claude Code a task and go and do something else. A glance at the lamp tells you where things stand.

| The bulb | Means | What you do |
| --- | --- | --- |
| Cyan, breathing slowly | Claude is working. | Nothing. |
| Orange-red | Claude is waiting for your permission. | Go and answer it. |
| Green, for a few seconds | The work is done. | Come back when you like. |
| Back to how it was | Nothing is running. | Use it as a normal lamp. |

Orange-red and green hold steady at full brightness. Cyan breathes slowly between full and 30% brightness, so you can tell working from waiting at a glance.

Everything runs on your own computer and home Wi-Fi. There is no account and no cloud service.

## 2. What you need

| Item | Notes |
| --- | --- |
| A Philips **WiZ** colour bulb | The box must say **WiZ**, **Wi-Fi** and **colour**. In India and Europe the base is E27; in the US it is A19 with an E26 base. |
| A lamp that fits it | E27 and E26 are the wide screw-in kind. If your holder is B22 (push and twist), add a B22-to-E27 adapter. |
| Home Wi-Fi with a 2.4 GHz band | Nearly every router has one. |
| A Mac | LightBridge is developed and tested on macOS. |
| A phone | Only once, to put the bulb on your Wi-Fi with the WiZ Connected app. |
| Claude Code | The agent that reports to the lamp. |

Do not buy Philips **Hue** (it needs a hub) or a white-only WiZ bulb (it cannot show colours).

Inside LightBridge, **Settings → What to buy** lists the two things to buy, which you can tick off as you get them. Under **Where to buy the bulb**, pick your country and it shows that country's shops.

![The What to buy section](images/settings-parts.png)

## 3. Install and open LightBridge

Download LightBridge from the [latest release](https://github.com/princealikhan/lightbridge/releases/latest): the `.dmg` for a Mac, the `-setup.exe` for Windows. On a Mac, open the `.dmg`, drag **LightBridge** into your Applications folder and open it. The three notes below the build commands apply to the downloaded app too.

**Building it yourself instead.** You need [Rust](https://rustup.rs) and Node.

**The Mac app (recommended).** A window and a menu-bar icon, with nothing else to keep running.

```sh
rustup target add x86_64-apple-darwin aarch64-apple-darwin
cd desktop
npx @tauri-apps/cli@2 build --target universal-apple-darwin
```

The app lands in `desktop/target/universal-apple-darwin/release/bundle/macos/`. Drag **LightBridge** into your Applications folder and open it.

- The first time, macOS asks whether LightBridge may find devices on your local network. Choose **Allow**, or it cannot reach the bulb.
- Closing the window only hides it. The lamp keeps working until you choose **Quit** from the menu-bar icon.
- On a Mac that did not build it, macOS blocks the app the first time with "LightBridge" Not Opened. Choose **Done** (not Move to Trash), open System Settings → Privacy & Security, scroll down to Security and choose **Open Anyway**. Then open LightBridge again and choose **Open**. It asks only once.

**Without the app.** Run `cd daemon && cargo build --release`, then double-click **Start LightBridge** in the project folder. The same screens open in your browser at <http://127.0.0.1:8765/>. Keep the folder outside Documents, Desktop and Downloads.

The first time, LightBridge opens on **Settings**. Work down the three sections under **Set up**: Bulb, Claude Code, Start at login. Each one shows its state beside its name, so you always know what is left.

## 4. Set up the bulb

**First, put the bulb on your Wi-Fi.** This is the only step that needs your phone.

1. Screw the bulb in and switch it on at the wall.
2. Install the **WiZ Connected** app on your phone ([iPhone](https://apps.apple.com/app/id1587655962) or [Android](https://play.google.com/store/apps/details?id=com.wizconnected.wiz2)) and follow it to add the bulb. It asks for your Wi-Fi password.
3. Make sure your Mac is on the same Wi-Fi as the bulb, not a guest network.

**Then, in LightBridge, open Settings → Bulb.**

![The Bulb section](images/settings-bulb.png)

1. Press **Find my bulb**. LightBridge looks for it on your Wi-Fi; there is nothing to type. If you own several WiZ bulbs it lists them and flashes the one you point at.
2. When the bulb is found, the section changes: **Test the signals** is now at the top. Press each button; it plays for a few seconds on the picture and on your real bulb.

No bulb yet? Choose **try the signals on screen** to see them on the picture only. To change bulbs later, press **Look again** under **Using a different bulb?**.

When the section says **Connected**, the bulb is done.

### If it says "Bulb needs a key"

Newer WiZ bulbs answer when LightBridge looks for them but refuse commands until you give it your WiZ home's key. You do this once.

1. Open the **WiZ Connected** app on your phone. Update it first if it is old.
2. Go to **Settings → Integrations → Local Integrations**.
3. Create the export link. It works for 15 minutes.
4. Open that link on your Mac. A file ending in `.json` lands in your Downloads folder.
5. In LightBridge, open **Settings → Bulb**, press **Choose the key file** and pick it.

The section changes to **Connected**.

> **Keep the key private.** Delete the downloaded file afterwards: anyone on your Wi-Fi who has it can control your bulbs. LightBridge keeps only the key, on your own computer.

## 5. Connect Claude Code

Open **Settings → Claude Code** and press **Connect Claude Code**.

![The Claude Code section](images/settings-claude-code.png)

This adds a few lines to Claude Code's settings file so that Claude Code tells LightBridge when it starts working, asks for permission and finishes. LightBridge keeps a copy of the file as it was, and leaves any hooks you already had in place.

**Open a new Claude Code session afterwards.** Sessions that were already open do not report.

If this section ever says **Needs an update**, press **Update the connection**. A newer LightBridge has learned to show something more, such as sub-agents.

## 6. Start at login

Open **Settings → Start at login** and press **Start with my Mac**.

![The Start at login section](images/settings-login.png)

From then on you never have to open LightBridge yourself. The lamp just works.

## 7. The dashboard

The dashboard is made to be left open on a spare screen. Reach it from **Dashboard** at the top of the Settings list.

![The dashboard, with its parts numbered](images/dashboard.png)

1. **A card for every session.** Each Claude Code session gets a card wired to the lamp. It shows the project, Claude's mark, its state, the first line of your latest prompt, the tool it last used and how long it has run.
2. **The lamp.** It shows exactly what your real bulb is showing. The session it is showing is the one with the lit card.
3. **The bottom edge.** It counts sessions, sub-agents, how many are working or waiting for you, and tool calls.

### When a session needs you

The lamp and the bulb turn orange-red, and the card says what Claude wants to do.

![A session waiting for permission](images/needs-you.png)

There is only one bulb, so with several sessions running:

- **The most urgent state wins.** One session waiting for you beats any number that are working.
- **Between two in the same state, the most recent wins.**

### Sub-agents

A session that has started sub-agents says so on its card, for example "2 of 3 sub-agents running".

![A card opened to show its sub-agents](images/subagents.png)

1. Click the card.
2. Its sub-agents fan out on the other side of the lamp, each with its kind, how long it has run, and whether it is running or done.

Click the card again, or press Esc, to close it.

### When nothing is running

The lamp dozes, and your real bulb goes back to exactly how it was before LightBridge touched it.

![The lamp asleep](images/asleep.png)

## 8. Give a project its own colour and sounds

By default every project glows cyan while working. Give a project its own colour and you can tell from across the room which one is busy.

Open **Settings → Projects**.

![The Projects section](images/settings-projects.png)

1. Press **Add a project** and type the project's whole folder path (such as `/Users/you/Code/shop`, or `C:\Users\you\shop` on Windows), or click one that is running now at the bottom of the section.
2. Pick its colour. The two menus under it give the project its own sounds, or leave them on **Usual sound**.

Changes save by themselves, and a new colour shows on the bulb for a few seconds. Folders inside a project use its colour. The project's colour is used for its permission alert too: working breathes, the alert holds steady. Finished is always green.

## 9. Timing

Open **Settings → Timing** to change how long each signal lasts.

![The Timing section](images/settings-timing.png)

| Setting | What it does |
| --- | --- |
| **Flash a permission alert for** | `0` keeps the bulb steady at full brightness. Set a number of seconds if you want the alert to flash first; it then holds steady. |
| **Stay green for** | How long green stays on once the work is done. |
| **Give up on a silent project after** | If Claude Code crashes mid-task it never says it has finished. After this long with no activity, the bulb stops glowing for that project. |

## 10. Sound

A sound can play when Claude needs you and when it has finished. It comes out of whatever your Mac is playing sound through, including a Bluetooth speaker.

A new install already plays two of LightBridge's own sounds: **Nudge** when Claude needs you and **Done** when it has finished.

Open **Settings → Sound**.

![The Sound section](images/settings-sound.png)

1. Choose the sound every project plays for each signal, or none. The menus list LightBridge's own sounds (Nudge, Done and Fah), six macOS sounds, and any you added.
2. Press **Choose an MP3** to add your own (up to 2 MB). It joins the list in every sound menu.

Each sound you added has **Play**, **Rename** and **Remove** beside it.

**Renaming** keeps the sound chosen wherever it is used.

![Renaming a sound](images/rename.png)

**Removing** deletes the file, so LightBridge asks first.

![Removing a sound](images/remove.png)

## 11. Appearance

Open **Settings → Appearance** to choose light or dark. The dashboard is always dark, so the lamp shows.

![The Appearance section, in light](images/settings-appearance.png)

## 12. When something is wrong

| What you see | What to do |
| --- | --- |
| **"No bulb found"** | Check in this order: the bulb is switched on at the wall; the WiZ app can control it; your Mac is on the same Wi-Fi, not a guest network; LightBridge is allowed under System Settings → Privacy & Security → Local Network. Then press **Find my bulb**. |
| **"Bulb needs a key"** | Follow [the key steps](#if-it-says-bulb-needs-a-key). If it worked before and stopped, you moved the bulb to another WiZ home: export the file again. |
| **The lamp on screen changes but the real bulb does not** | Look at the top right of the dashboard. If it does not say **Bulb connected**, see the two rows above. If you own several WiZ bulbs, press **Look again** in the Bulb section and choose the right one. |
| **No card appears when Claude Code works** | Claude Code is not connected (section 5), or the session was opened before you connected it. Open a new session. |
| **A card never shows sub-agents** | Open **Settings → Claude Code** and press **Update the connection**, then open a new session. |
| **The bulb stays cyan after you pressed Esc** | It clears on your next prompt, or after the silent limit under Timing. |
| **It does not start at login** | If you moved the app, open it once. If you moved the folder, turn Start at login off and on again. |
| **"Your settings file is damaged"** | LightBridge is running on its defaults and cannot save. The banner says what is wrong. Mend `config.json` or delete it, then start LightBridge again. |

## 13. Removing LightBridge

1. Open **Settings → Start at login** and press **Stop starting with my Mac**.
2. Open **Settings → Claude Code** and press **Disconnect Claude Code**. This removes only LightBridge's own lines.
3. Quit LightBridge and delete the app (or its folder).
4. Optionally delete `~/Library/Application Support/LightBridge` (your settings and sounds) and `~/.claude/settings.json.before-lightbridge` (the copy of your Claude Code settings).

---

For how it works inside, the settings file, the local API and privacy, see the [README](../README.md).

The pictures in this guide were taken with SmartShot from a demonstration copy with made-up projects.
