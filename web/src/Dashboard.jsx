import { useEffect, useLayoutEffect, useRef, useState } from "react";
import claudeLogo from "../../assets/llms/claude-dark.svg";
import { Badge } from "./components/ui/badge";
import { NAMES, TRY_PROJECT, leaf, plural, span } from "./lib";
import { Lamp } from "./Lamp";

// An agent's own mark on its cards, drawn in the project's colour. Agents without one keep the plain dot.
export const LOGOS = { claude: claudeLogo };
export const TONE = { thinking: "info", needs_permission: "warning", finished: "success" };
export const RANK = { needs_permission: 0, thinking: 1, finished: 2 };
export const doing = (s) =>
  s.state === "needs_permission" ? (s.tool ? `Wants to use ${s.tool}` : "Asking for your permission")
  : s.state === "finished" ? "Finished its turn"
  : s.tool ? `Last used ${s.tool}` : "Reading your prompt";

/* ---------- Dashboard ---------- */

export const CARD = { w: 296, h: 142 };
export const SUB = { w: 236, h: 60 }; // a sub-agent's card
export const helpers = (subs) => {
  const running = subs.filter((sub) => sub.running).length;
  return running ? `${running} of ${plural(subs.length, "sub-agent")} running` : `${plural(subs.length, "sub-agent")} done`;
};

// A line with rounded corners from a card's edge across and up or down to the lamp.
export function wire(x1, y1, x2, y2) {
  const mid = (x1 + x2) / 2;
  const r = Math.min(14, Math.abs(y2 - y1) / 2, Math.abs(x2 - x1) / 4);
  if (r < 1) return `M${x1} ${y1}H${x2}`;
  const sx = Math.sign(x2 - x1), sy = Math.sign(y2 - y1);
  return `M${x1} ${y1}H${mid - sx * r}Q${mid} ${y1} ${mid} ${y1 + sy * r}V${y2 - sy * r}Q${mid} ${y2} ${mid + sx * r} ${y2}H${x2}`;
}

/* The view to leave on a spare screen: the lamp in the middle and a card for every session, wired to it.
   The wire of a working session carries a moving pulse; the session the lamp is showing is lit.
   A session that started sub-agents opens on a click: its sub-agents fan out on the far side of the lamp. */
export function Board({ state, bar }) {
  // What still stands between a new user and a working lamp: [what is missing, the link's words, where it goes].
  const todo = !state.bulb.answering ? ["The lamp has no bulb yet.", "Set up your bulb", "#settings/bulb"]
    : state.bulb.writes === "needs_key" || state.bulb.writes === "wrong_key" ? ["Your bulb needs a key before it can light up.", "Add the key", "#settings/bulb"]
    : !state.hooks_installed ? ["Claude Code is not connected yet.", "Connect Claude Code", "#settings/claude"] : null;
  const stage = useRef();
  const [box, setBox] = useState({ w: 0, h: 0 });
  const [open, setOpen] = useState(null); // the session whose sub-agents are showing
  useLayoutEffect(() => {
    // Measure at once, so the first paint already has the wires and the lamp at its real size.
    const measure = () => setBox({ w: stage.current.clientWidth, h: stage.current.clientHeight });
    measure();
    const watch = new ResizeObserver(measure);
    watch.observe(stage.current);
    return () => watch.disconnect();
  }, []);
  useEffect(() => {
    const close = (e) => e.key === "Escape" && setOpen(null);
    window.addEventListener("keydown", close);
    return () => window.removeEventListener("keydown", close);
  }, []);

  const all = state.sessions.filter((s) => s.project !== TRY_PROJECT).sort((a, b) => RANK[a.state] - RANK[b.state] || a.age_seconds - b.age_seconds);
  const perSide = Math.max(1, Math.floor((box.h - 230) / (CARD.h + 16)));
  const shown = all.slice(0, perSide * 2);
  const waiting = all.filter((s) => s.state === "needs_permission").length;
  const working = all.filter((s) => s.state === "thinking").length;
  const subCount = all.reduce((sum, s) => sum + s.subs.length, 0);
  const showing = state.showing;

  // The lamp grows with the screen; its glass sits about three quarters of the way down the drawing.
  const artH = Math.min(480, Math.max(272, box.h * 0.45));
  const lamp = { x: box.w / 2, y: artH * 0.743, half: artH * 0.2 };
  const reach = Math.min(box.w / 2 - CARD.w - 24, 340);
  const column = (count, gap, half) => Math.max(lamp.y - ((count - 1) * gap) / 2, 84 + half); // where a column of cards starts
  const gap = CARD.h + 16;
  const top = column(Math.ceil(shown.length / 2), gap, CARD.h / 2);
  const nodes = shown.map((s, i) => {
    const left = i % 2 === 0;
    const y = top + Math.floor(i / 2) * gap;
    const edge = lamp.x + (left ? -reach : reach);
    return { s, id: s.project + "\n" + s.session_id, left, y, edge, x: left ? edge - CARD.w : edge, onLamp: showing && showing.project === s.project && showing.state === s.state };
  });
  const opened = nodes.find((n) => n.id === open && n.s.subs.length > 0);
  // Its sub-agents take the other side of the lamp, so the sessions there step aside while it is open.
  const visible = nodes.filter((n) => !opened || n.left === opened.left);
  const subGap = SUB.h + 12;
  const subs = opened ? opened.s.subs.slice(-Math.max(1, Math.floor((box.h - 230) / subGap))) : [];
  const subTop = column(subs.length, subGap, SUB.h / 2);
  const subNodes = subs.map((sub, i) => {
    const edge = lamp.x + (opened.left ? reach : -reach);
    return { sub, y: subTop + i * subGap, edge, x: opened.left ? edge : edge - SUB.w };
  });

  return (
    <Lamp showing={showing} bar={bar} className="board" stageRef={stage} style={{ "--art-h": `${artH}px`, "--by": `${lamp.y}px` }}>
      {box.w > 0 && (
        <>
          <svg className="wires" width={box.w} height={box.h} aria-hidden="true">
            {visible.map(({ s, id, left, y, edge, onLamp }) => {
              const d = wire(edge, y, lamp.x + (left ? -lamp.half : lamp.half), lamp.y);
              return (
                <g key={id} className={`${s.state} ${onLamp || opened?.id === id ? "on-lamp" : ""}`} style={{ "--c": s.color }}>
                  <path d={d} />
                  {s.state === "thinking" && <path className="pulse" d={d} pathLength="1" />}
                  <circle cx={edge} cy={y} r="3.5" />
                </g>
              );
            })}
            {subNodes.map(({ sub, y, edge }) => {
              const d = wire(lamp.x + (opened.left ? lamp.half : -lamp.half), lamp.y, edge, y);
              return (
                <g key={sub.id} className="on-lamp" style={{ "--c": opened.s.color }}>
                  <path d={d} />
                  {sub.running && <path className="pulse" d={d} pathLength="1" />}
                  <circle cx={edge} cy={y} r="3.5" />
                </g>
              );
            })}
          </svg>
          <ul className="nodes" data-theme="dark">
            {visible.map(({ s, id, x, y, onLamp }) => {
              const Card = s.subs.length ? "button" : "div"; // only a session with sub-agents has anything to open
              const isOpen = opened?.id === id;
              return (
                <li key={id} className={`${onLamp ? "on-lamp" : ""} ${isOpen ? "open" : ""}`} style={{ left: x, top: y - CARD.h / 2, width: CARD.w, height: CARD.h, "--c": s.color }}>
                  <Card className="node" {...(s.subs.length ? { type: "button", "aria-expanded": isOpen, onClick: () => setOpen(isOpen ? null : id) } : {})}>
                    <span className="panel">
                      <span className="node-head">
                        <span className={`swatch ${LOGOS[s.agent] ? "logo" : ""}`} style={LOGOS[s.agent] && { "--logo": `url("${LOGOS[s.agent]}")` }} />
                        <span className="who">
                          <strong title={s.project}>{leaf(s.project)}</strong>
                          <span>{s.agent === "claude" ? "Claude Code" : s.agent || "Agent"}</span>
                        </span>
                        <Badge tone={TONE[s.state]} dot live={s.state !== "finished"}>{NAMES[s.state]}</Badge>
                      </span>
                      <span className="doing" title={s.task || undefined}>{s.task || doing(s)}</span>
                    </span>
                    <span className="meta">
                      <span>{s.subs.length ? helpers(s.subs) : s.task ? doing(s) : plural(s.calls, "tool call")}</span>
                      <span>{span(s.running_seconds)}</span>
                    </span>
                  </Card>
                </li>
              );
            })}
            {subNodes.map(({ sub, x, y }) => (
              <li key={sub.id} className="on-lamp sub" style={{ left: x, top: y - SUB.h / 2, width: SUB.w, height: SUB.h, "--c": opened.s.color }}>
                <div className="node">
                  <span className="panel">
                    <span className="node-head">
                      <span className="who">
                        <strong>{sub.kind}</strong>
                        <span>{span(sub.seconds)}</span>
                      </span>
                      <Badge tone={sub.running ? "info" : "success"} dot live={sub.running}>{sub.running ? "Running" : "Done"}</Badge>
                    </span>
                  </span>
                </div>
              </li>
            ))}
          </ul>
        </>
      )}
      {all.length === 0 && (todo
        ? <p className="hint">{todo[0]} <a href={todo[2]}>{todo[1]}</a></p>
        : <p className="hint">Start Claude Code in any project and it appears here.</p>)}
      {/* One bar along the bottom: what the lamp shows now, the counts, and what the colours mean. */}
      <footer className="statusbar">
        <div className="now" aria-live="polite" style={{ "--c": showing ? showing.color : "var(--fixture)" }}>
          <strong>{showing ? NAMES[showing.state] : "Off"}</strong>
          {!showing ? <span>Nothing is running.</span> : showing.project === TRY_PROJECT ? <span>This is a test.</span> : <span title={showing.project}>{leaf(showing.project)}</span>}
        </div>
        <div className="tally">
          <span>{all.length === 0 ? "No sessions" : plural(all.length, "session")}</span>
          {subCount > 0 && <span>{plural(subCount, "sub-agent")}</span>}
          {working > 0 && <span>{working} working</span>}
          {waiting > 0 && <span className="warn">{waiting} waiting for you</span>}
          {all.length > 0 && <span>{plural(all.reduce((sum, s) => sum + s.calls, 0), "tool call")}</span>}
          {all.length > shown.length && <span>{all.length - shown.length} more not shown</span>}
        </div>
        <div className="legend" aria-hidden="true">
          <span style={{ "--c": "#00D2FF" }}>Thinking</span>
          <span style={{ "--c": "#FF3C00" }}>Waiting for your OK</span>
          <span style={{ "--c": "#00FF00" }}>Finished</span>
        </div>
      </footer>
    </Lamp>
  );
}
