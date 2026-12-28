import { useEffect, useRef, useState } from "react";
import { Button } from "../components/ui/button";
import { ColorPicker } from "../components/ui/color-picker";
import { Select } from "../components/ui/select";
import { TextField } from "../components/ui/text-field";
import { PlusIcon, TrashIcon } from "../icons/src";
import { Note, SIGNALS, TRY_PROJECT, leaf, post } from "../lib";

// Colours that read clearly on a real bulb and stay apart from the green of "finished".
export const SWATCHES = ["#00D2FF", "#B45CFF", "#FF4FA3", "#FFB020", "#FF3C00", "#3D7BFF"];

export function Projects({ state, refresh }) {
  const next = useRef(0);
  const [rows, setRows] = useState(() => Object.entries(state.config.colors).map(([path, color]) => ({ id: next.current++, path, color, sounds: state.config.project_sounds[path] || {} })));
  const [note, setNote] = useState(null);
  const [errors, setErrors] = useState({});
  const known = [...new Set(state.sessions.map((s) => s.project).filter((p) => p !== TRY_PROJECT))];
  const unlisted = known.filter((p) => !rows.some((r) => r.path.trim() === p));
  const folder = (path) => path.trim().replace(/\\/g, "/").replace(/\/+$/, "") + "/"; // Windows writes \\, agents may report either
  const running = (path) => known.some((p) => folder(p).startsWith(folder(path)));
  const edited = useRef(false); // nothing to save until the person changes something
  const preview = useRef(null); // the folder whose new colour should show on the bulb once saved
  const timer = useRef();
  const update = (rows) => { edited.current = true; setRows(rows); };
  const add = (path) => update([...rows, { id: next.current++, path, color: "#B45CFF", sounds: {} }]);
  // A project's own sound: a name, null for silence, or left out to use the sound every project gets.
  const sound = (row, signal, value) => {
    const sounds = { ...row.sounds };
    if (value === "") delete sounds[signal]; else sounds[signal] = value === "-" ? null : value;
    if (sounds[signal]) post("/sound", { name: value }).catch(() => {}); // hear what you picked
    change(row.id, { sounds });
  };
  const change = (id, patch) => {
    if (patch.color) preview.current = id;
    update(rows.map((r) => (r.id === id ? { ...r, ...patch } : r)));
  };

  // There is no Save button: a change is saved a moment after you stop typing or pick a colour.
  useEffect(() => {
    if (!edited.current) return;
    const wait = setTimeout(async () => {
      const colors = {};
      const project_sounds = {};
      const found = {};
      for (const row of rows) {
        const path = row.path.trim();
        if (!path) continue; // a row just added, not filled in yet
        if (!/^(\/|[A-Za-z]:[\\/])/.test(path)) found[row.id] = "Use the whole folder path, such as /Users/you/Code/shop. In Finder: right-click the folder, hold Option, choose Copy as Pathname.";
        else if (path in colors) found[row.id] = "This folder is already in the list.";
        else {
          colors[path] = row.color;
          const kept = Object.fromEntries(Object.entries(row.sounds).filter(([, name]) => name === null || state.sound_names.includes(name))); // a removed sound is forgotten
          if (Object.keys(kept).length) project_sounds[path] = kept;
        }
      }
      setErrors(found);
      if (Object.keys(found).length) return setNote({ kind: "bad", title: "Not saved yet", text: "Fix the marked folder and it saves by itself." });
      try {
        await post("/config", { colors, project_sounds });
        const shown = rows.find((r) => r.id === preview.current && r.path.trim());
        preview.current = null;
        setNote({ text: shown ? "Saved. Showing the new colour on the bulb for a few seconds." : "Saved." });
        if (shown) {
          const send = (state) => post("/event", { project: shown.path.trim(), session_id: "try:" + shown.path.trim(), state });
          clearTimeout(timer.current);
          await send("thinking");
          timer.current = setTimeout(() => send("idle").then(refresh, () => {}), 6000);
        }
        refresh();
      } catch (problem) {
        setNote({ kind: "bad", title: "Not saved", text: problem instanceof TypeError ? "LightBridge is not running. Open LightBridge, then change something again." : problem.message });
      }
    }, 700);
    return () => clearTimeout(wait);
  }, [rows]); // eslint-disable-line react-hooks/exhaustive-deps

  return (
    <>
      {rows.length === 0 ? <p>Until you add one, every project glows cyan.</p> : <p className="quiet">Folders inside a project use its colour. Finished is always green.</p>}
      <ul className="rows">
        {rows.map((row) => (
          <li key={row.id}>
            {/* The field cuts a long path short, hiding the one part that tells two folders apart. */}
            <span className="rowname">
              <strong>{leaf(row.path) || "New project"}</strong>
              {row.path.trim() && <span className="quiet">{running(row.path) ? "running now" : "not running now"}</span>}
            </span>
            <TextField className="grow" inputClassName="path" list="known" value={row.path} onChange={(e) => change(row.id, { path: e.target.value })} placeholder="/Users/you/Code/my-project" spellCheck={false} aria-label="Project folder" error={errors[row.id]} />
            <ColorPicker value={row.color} onValueChange={(color) => change(row.id, { color })} label="Lamp colour" showValue align="end" presets={SWATCHES} />
            <Button variant="ghost" size="sm" icon={<TrashIcon />} onClick={() => update(rows.filter((r) => r.id !== row.id))}>Remove</Button>
            {state.sound_names.length > 0 && (
              <span className="rowsounds">
                {SIGNALS.map(([signal, label, short]) => (
                  <Select key={signal} size="sm" label={short} aria-label={label} value={row.sounds[signal] === null ? "-" : row.sounds[signal] || ""} onChange={(value) => sound(row, signal, value)}
                    options={[{ value: "", label: "Usual sound" }, { value: "-", label: "No sound" }, ...state.sound_names.map((name) => ({ value: name, label: name }))]} />
                ))}
              </span>
            )}
          </li>
        ))}
      </ul>
      <div className="acts">
        <Button variant="secondary" icon={<PlusIcon />} onClick={() => add("")}>Add a project</Button>
        <span className="quiet saved" role="status">{note && !note.kind ? note.text : "Changes save by themselves."}</span>
      </div>
      {unlisted.length > 0 && (
        <div className="suggest">
          <p>Running now, without a colour of its own. Click one to add it:</p>
          <div className="acts">{unlisted.map((p) => <Button key={p} variant="ghost" size="sm" icon={<PlusIcon />} onClick={() => add(p)}>{leaf(p)}</Button>)}</div>
        </div>
      )}
      <datalist id="known">{known.map((p) => <option key={p} value={p} />)}</datalist>
      <Note note={note && note.kind ? note : null} />
    </>
  );
}
