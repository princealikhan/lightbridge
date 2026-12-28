import { useEffect, useState } from "react";
import { SettingsIcon } from "./icons/src";
import markUrl from "./assets/mark.svg";
import tabWorking from "./assets/favicon-working.svg";
import tabNeedsYou from "./assets/favicon-needs-you.svg";
import tabFinished from "./assets/favicon-finished.svg";
import tabOff from "./assets/favicon-off.svg";
import { useLightBridge } from "./lib";
import { Board } from "./Dashboard";
import { Settings } from "./Settings";

// The browser tab's icon follows the lamp, so a pinned or background tab still tells you the state.
const TAB_ICON = { thinking: tabWorking, needs_permission: tabNeedsYou, finished: tabFinished };

/* ---------- Shell ---------- */

export default function App() {
  const { state, offline, refresh } = useLightBridge();
  const [theme, setTheme] = useState(() => document.documentElement.dataset.theme || "dark");
  const flip = () => {
    const next = theme === "dark" ? "light" : "dark";
    document.documentElement.dataset.theme = next;
    localStorage.setItem("theme", next);
    setTheme(next);
  };
  // Two views: the dashboard, and everything you set once (setup, colours, timing) behind Settings.
  const [hash, setHash] = useState(location.hash);
  useEffect(() => {
    const on = () => setHash(location.hash);
    addEventListener("hashchange", on);
    return () => removeEventListener("hashchange", on);
  }, []);
  // First visit before Claude Code is connected: start in Settings, where the setup steps are.
  const loaded = !!state;
  useEffect(() => {
    if (loaded && !location.hash && !state.hooks_installed) location.hash = "settings";
  }, [loaded]); // eslint-disable-line react-hooks/exhaustive-deps
  const board = hash === "" || hash === "#board";
  const section = hash.split("/")[1];
  const lampState = state ? (state.showing ? state.showing.state : "off") : null;
  useEffect(() => {
    if (lampState) document.querySelector('link[rel="icon"]').href = TAB_ICON[lampState] || tabOff;
  }, [lampState]);

  const bulb = !state ? null : state.bulb.answering && (state.bulb.writes === "needs_key" || state.bulb.writes === "wrong_key") ? ["", "Bulb needs a key"] : state.bulb.answering ? ["on", "Bulb connected"] : state.bulb.checked ? ["", "No bulb found"] : ["", "Looking for the bulb…"];

  const bar = (
    <>
      <img src={markUrl} alt="" width="26" height="26" />
      <div className="brand">
        <strong>LightBridge</strong>
        <span>A lamp that tells you when Claude needs you</span>
      </div>
      {bulb && (bulb[0] ? <span className="bulb on" role="status">{bulb[1]}</span> : <a className="bulb" href="#settings/bulb" role="status">{bulb[1]}</a>)}
      <a className="theme" href="#settings"><SettingsIcon size={16} />Settings</a>
    </>
  );

  return (
    <>
      <main>
        {offline && <p className="banner" role="alert">LightBridge is not running, so nothing here can be saved. Open LightBridge to bring it back.</p>}
        {state?.config_problem && <p className="banner" role="alert">Your settings file is damaged, so LightBridge is using its defaults and cannot save changes. Mend or delete it, then start LightBridge again. {state.config_problem}</p>}
        {state && board && <Board state={state} bar={bar} />}
        {state && !board && <Settings state={state} refresh={refresh} at={section} theme={theme} flip={flip} />}
      </main>
    </>
  );
}
