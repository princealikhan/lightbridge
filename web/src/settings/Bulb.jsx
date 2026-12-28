import { useRef, useState } from "react";
import { Button } from "../components/ui/button";
import { TextField } from "../components/ui/text-field";
import { AlertIcon, BreatheIcon, CheckCircleIcon, PowerIcon, SearchIcon } from "../icons/src";
import { Lamp } from "../Lamp";
import { FileButton, Note, TRY_PROJECT, post, useAction } from "../lib";

export function Signals({ state, refresh }) {
  const timer = useRef();
  const { note, run } = useAction(refresh);
  const play = (signal) =>
    run(async () => {
      const send = (s) => post("/event", { project: TRY_PROJECT, session_id: "try", state: s });
      clearTimeout(timer.current);
      await send(signal);
      if (signal !== "finished" && signal !== "idle") timer.current = setTimeout(() => send("idle").then(refresh, () => {}), 9000);
    });
  return (
    <>
      <p>{state.bulb.answering ? "Each one plays for a few seconds, here and on your real bulb." : "No bulb yet, so each one plays on this page only."}</p>
      <div className="acts">
        <Button variant="secondary" icon={<BreatheIcon />} onClick={() => play("thinking")}>Thinking</Button>
        <Button variant="secondary" icon={<AlertIcon />} onClick={() => play("needs_permission")}>Permission alert</Button>
        <Button variant="secondary" icon={<CheckCircleIcon />} onClick={() => play("finished")}>Finished</Button>
        <Button variant="ghost" icon={<PowerIcon />} onClick={() => play("idle")}>Off</Button>
      </div>
      <Note note={note} />
      <Lamp showing={state.showing} className="mini" />
    </>
  );
}

// Signify's own app, needed once to put the bulb on Wi-Fi and, for newer bulbs, to export the key.
const WIZ_APP = { iphone: "https://apps.apple.com/app/id1587655962", android: "https://play.google.com/store/apps/details?id=com.wizconnected.wiz2" };

export function Wifi() {
  return (
    <>
      <ol>
        <li>Screw the bulb in and switch it on at the wall.</li>
        <li>Install the <strong>WiZ Connected</strong> app on your phone (<a href={WIZ_APP.iphone} target="_blank" rel="noopener">iPhone</a> or <a href={WIZ_APP.android} target="_blank" rel="noopener">Android</a>) and follow it to add the bulb. It asks for your Wi-Fi password.</li>
        <li>Make sure this computer is on the same Wi-Fi as the bulb, not a guest network.</li>
      </ol>
    </>
  );
}

export function Find({ state, refresh }) {
  const look = useAction(refresh);
  const pick = useAction(refresh);
  const [bulbs, setBulbs] = useState([]);
  const search = () =>
    look.run(async () => {
      look.setNote({ text: "Looking…" });
      const found = await post("/bulb", {});
      setBulbs(found.bulbs);
      if (found.bulbs.length > 1) return { kind: "ok", title: `Found ${found.bulbs.length} bulbs`, text: "Choose the one to use below." };
      if (found.answering && (found.writes === "needs_key" || found.writes === "wrong_key")) { look.setNote(null); return null; }
      if (found.answering) return { kind: "ok", title: "Found your bulb", text: "Press a signal above and watch the real bulb." };
      return {
        kind: "bad",
        title: "No bulb answered",
        text: "Check these three things, then press Find my bulb again.",
        checks: ["The bulb is switched on at the wall.", "The WiZ app on your phone can turn it on and off.", "This computer is on the same Wi-Fi as the bulb, not a guest network."],
      };
    });
  const key = useAction(refresh);
  const [keyText, setKeyText] = useState("");
  const locked = state.bulb.answering && (state.bulb.writes === "needs_key" || state.bulb.writes === "wrong_key");
  const useKey = (typed) =>
    key.run(async () => {
      if (!/^[0-9a-f]{32}$/.test(typed)) return { kind: "bad", title: "That is not the key", text: "The key is 32 characters long and uses only the digits 0-9 and the letters a-f." };
      await post("/config", { signing_key: typed });
      const now = await post("/bulb", {});
      if (now.writes === "ok") { setKeyText(""); return { kind: "ok", title: "The bulb accepts the key", text: "Press a signal above and watch the real bulb." }; }
      return { kind: "bad", title: "The bulb refused that key", text: "Export the file again from the WiZ app. It must come from the home this bulb is in." };
    });
  // The export file is read here in the browser; only the key inside it is sent to LightBridge.
  const readExport = async (file) => {
    let found = "";
    try { found = String(JSON.parse(await file.text()).udp_signing_key || ""); } catch { /* not JSON: reported below */ }
    if (!found) return key.setNote({ kind: "bad", title: "That file has no key in it", text: "Choose the .json file the WiZ app gave you under Local Integrations." });
    useKey(found.trim().toLowerCase());
  };
  const flash = (bulb) => pick.run(async () => { await post("/flash", { ip: bulb.ip }); });
  const use = (bulb) => pick.run(async () => { await post("/config", { bulb_mac: bulb.mac }); return { kind: "ok", title: "Saved", text: "LightBridge will use that bulb from now on." }; });
  const inUse = (bulb) => (state.config.bulb_mac ? bulb.mac === state.config.bulb_mac : bulb.ip === state.bulb.ip);

  return (
    <>
      {locked && (
        <div className="choose">
          <h3>Your bulb needs a key</h3>
          <p>LightBridge found your bulb. Newer WiZ bulbs only take commands that carry your home's key. You get it once, from the WiZ app.</p>
          <ol className="steps">
            <li>On your phone, open the <strong>WiZ Connected</strong> app.</li>
            <li>Go to <strong>Settings</strong>, <strong>Integrations</strong>, <strong>Local Integrations</strong>.</li>
            <li>Create the export link and open it on this computer within 15 minutes. A <strong>.json</strong> file downloads.</li>
            <li>Choose that file here.</li>
          </ol>
          <div className="acts">
            <FileButton accept=".json,application/json" disabled={key.busy} onFile={readExport}>Choose the key file</FileButton>
          </div>
          <details>
            <summary>Paste the key instead</summary>
            <p>Open the file in a text editor and copy the 32 characters after <strong>udp_signing_key</strong>.</p>
            <div className="acts">
              <TextField className="grow" inputClassName="path" value={keyText} onChange={(e) => setKeyText(e.target.value)} placeholder="32 characters" spellCheck={false} aria-label="WiZ signing key" />
              <Button onClick={() => useKey(keyText.trim().toLowerCase())} loading={key.busy}>Save key</Button>
            </div>
          </details>
          <Note note={key.note} />
          <p className="quiet">The key stays on this computer. Delete the file afterwards: anyone on your Wi-Fi who has it can control your bulbs.</p>
        </div>
      )}
      {locked ? <h3>Wrong bulb?</h3> : <p>LightBridge looks for the bulb on your Wi-Fi. It takes a few seconds.</p>}
      <div className="acts">
        <Button variant={state.bulb.answering ? "secondary" : "primary"} icon={<SearchIcon />} onClick={search} loading={look.busy}>{state.bulb.answering ? "Look again" : "Find my bulb"}</Button>
      </div>
      <Note note={look.note} />
      {bulbs.length > 1 && (
        <div className="choose">
          <p>You have more than one WiZ bulb. Press <strong>Flash it</strong> and watch which lamp blinks, then choose the one for LightBridge.</p>
          <ul className="list">
            {bulbs.map((bulb, i) => (
              <li key={bulb.ip}>
                <span className="grow">Bulb {i + 1} <span className="quiet">({bulb.on ? "on" : "off"} now)</span></span>
                <Button variant="secondary" size="sm" onClick={() => flash(bulb)} disabled={pick.busy}>Flash it</Button>
                {inUse(bulb) ? <span className="chosen"><CheckCircleIcon size={16} /> In use</span> : <Button size="sm" onClick={() => use(bulb)} disabled={pick.busy || !bulb.mac}>Use this bulb</Button>}
              </li>
            ))}
          </ul>
          <Note note={pick.note} />
        </div>
      )}
    </>
  );
}

export function Bulb({ state, refresh }) {
  // No reply to the write check is not a refusal: only a bulb that asks for a key is treated as locked.
  const ready = state.bulb.answering && state.bulb.writes !== "needs_key" && state.bulb.writes !== "wrong_key";
  const [trying, setTrying] = useState(false);
  return (
    <>
      {ready ? (
        <>
          <h3>Test the signals</h3>
          <Signals state={state} refresh={refresh} />
          <h3>Using a different bulb?</h3>
        </>
      ) : !state.bulb.answering && (
        <>
          <h3>First, put the bulb on your Wi-Fi</h3>
          <Wifi />
          <h3>Then find it</h3>
        </>
      )}
      {/* One Find, always in this place: it keeps its list of bulbs and its notes while the bulb's state changes around it. */}
      <Find key="find" state={state} refresh={refresh} />
      {!state.bulb.answering && (
        <>
          <p>No bulb yet? See <a href="#settings/parts">What to buy</a>. You can still <a href="#settings/bulb" onClick={(e) => { e.preventDefault(); setTrying(true); }}>try the signals on screen</a>.</p>
          {trying && <Signals state={state} refresh={refresh} />}
        </>
      )}
    </>
  );
}
