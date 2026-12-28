import { useEffect, useRef } from "react";
import { LOGOS } from "./Dashboard";
import { BagIcon, BreatheIcon, ClockIcon, FolderIcon, PowerIcon, ScreenIcon, SunIcon, WifiIcon } from "./icons/src";
import markUrl from "./assets/mark.svg";
import { Bulb } from "./settings/Bulb";
import { Parts } from "./settings/Buy";
import { Connect } from "./settings/Claude";
import { Login } from "./settings/Login";
import { Look } from "./settings/Look";
import { Projects } from "./settings/Projects";
import { Sound } from "./settings/Sound";
import { Timing } from "./settings/Timing";

export function Settings({ state, refresh, at, theme, flip }) {
  const needsKey = state.bulb.answering && (state.bulb.writes === "needs_key" || state.bulb.writes === "wrong_key");
  const ready = state.bulb.answering && !needsKey;
  // Set up: the three things that must be right for the bulb to work. Preferences: optional. Each has one home.
  const groups = [
    { name: "Set up", items: [
      { id: "bulb", label: "Bulb", icon: <WifiIcon size={16} />, about: "The bulb LightBridge lights up.", status: ready ? ["ok", "Connected"] : needsKey ? ["todo", "Needs a key"] : ["todo", "Not found"], body: <Bulb state={state} refresh={refresh} /> },
      { id: "claude", label: "Claude Code", icon: <span className="mark" style={{ "--logo": `url("${LOGOS.claude}")` }} aria-hidden="true" />, about: "How Claude Code tells LightBridge what it is doing.", status: !state.hooks_installed ? ["todo", "Not connected"] : state.hooks_current ? ["ok", "Connected"] : ["todo", "Needs an update"], body: <Connect state={state} refresh={refresh} /> },
      { id: "login", label: "Start at login", icon: <PowerIcon size={16} />, about: "Keep LightBridge running without opening anything.", status: state.autostart ? ["ok", "On"] : ["todo", "Off"], body: <Login state={state} refresh={refresh} /> },
    ] },
    { name: "Preferences", items: [
      { id: "colours", label: "Projects", icon: <FolderIcon size={16} />, about: "Give a project its own colour and sounds, so you can tell from across the room which one is busy.", body: <Projects key={state.sound_names.join("/")} state={state} refresh={refresh} /> },
      { id: "timing", label: "Timing", icon: <ClockIcon size={16} />, about: "How long each signal lasts.", body: <Timing state={state} refresh={refresh} /> },
      { id: "sound", label: "Sound", icon: <BreatheIcon size={16} />, about: "Play a sound when Claude needs you or has finished. It uses whatever your Mac is playing sound through.", body: <Sound state={state} refresh={refresh} /> },
      { id: "look", label: "Appearance", icon: <SunIcon size={16} />, about: "How this page looks. The dashboard is always dark, so the lamp shows.", body: <Look theme={theme} flip={flip} /> },
    ] },
    { name: "Help", items: [
      { id: "parts", label: "What to buy", icon: <BagIcon size={16} />, about: "Two things. Tick them off as you get them.", body: <Parts /> },
    ] },
  ];
  const all = groups.flatMap((g) => g.items);
  const setup = groups[0].items;
  const open = all.find((i) => i.id === at);
  // No section named: go to the first thing that still needs doing, and say so in the address.
  useEffect(() => {
    if (!open) location.replace(`#settings/${(setup.find((i) => i.status[0] === "todo") || all[0]).id}`);
  }, [open]); // eslint-disable-line react-hooks/exhaustive-deps
  const done = setup.filter((i) => i.status[0] === "ok").length;
  const content = useRef();
  useEffect(() => { content.current.scrollTop = 0; }, [at]); // each section opens at its top

  return (
    <div className="settings">
      <aside className="side">
        <div className="app">
          <img src={markUrl} alt="" width="22" height="22" />
          <strong>LightBridge</strong>
        </div>
        <a href="#board"><ScreenIcon size={16} /><span className="grow">Dashboard</span></a>
        <nav aria-label="Settings">
          {groups.map((group) => (
            <div key={group.name}>
              <h2>{group.name}{group.items === setup && <span>{done === setup.length ? "All done" : `${done} of ${setup.length} done`}</span>}</h2>
              <ul>
                {group.items.map((item) => (
                  <li key={item.id}>
                    <a href={`#settings/${item.id}`} aria-current={item === open ? "page" : undefined}>
                      {item.icon}
                      <span className="grow">{item.label}</span>
                      {item.status && <span className={`state ${item.status[0]}`}>{item.status[1]}</span>}
                    </a>
                  </li>
                ))}
              </ul>
            </div>
          ))}
        </nav>
      </aside>
      <div className="content" ref={content}>
      {/* Every section stays mounted, so unsaved edits survive a look at another section. */}
      {all.map((item) => (
        <section key={item.id} className="pane prose" hidden={item !== open} aria-labelledby={`pane-${item.id}`}>
          <header>
            <h1 id={`pane-${item.id}`}>{item.label}</h1>
            {item.status && <span className={`state ${item.status[0]}`}>{item.status[1]}</span>}
            <p>{item.about}</p>
          </header>
          {item.body}
        </section>
      ))}
      </div>
    </div>
  );
}
