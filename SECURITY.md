# Security

## Reporting a problem

Please do not open a public issue for a security problem. Open the **Security** tab of this repository and choose **Report a vulnerability**. That sends a private report to the maintainer.

Say what you found, how to reproduce it, and which version and operating system you used. You should get an answer within a week. This is a spare-time project, so there is no bounty.

## What counts

LightBridge runs a small server on your own computer (`127.0.0.1:8765`) and talks to one bulb on your local network. Examples worth reporting:

- A web page or another device on the network that can reach the server or change its settings.
- Any way to read the bulb's signing key, which must stay in `config.json` on your computer and is never sent to the page.
- A request that makes LightBridge read or write a file outside its own folder or Claude Code's settings file.
- A change to Claude Code's settings that LightBridge does not undo when you disconnect it.

Not security problems here: anyone on your Wi-Fi being able to control a WiZ bulb (that is how the bulb works), and the downloads being unsigned (see the README).

## Supported versions

Only the latest release gets fixes.
