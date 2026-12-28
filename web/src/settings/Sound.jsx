import { useState } from "react";
import { Button } from "../components/ui/button";
import { AlertDialog, Dialog } from "../components/ui/dialog";
import { Select } from "../components/ui/select";
import { TextField } from "../components/ui/text-field";
import { TrashIcon } from "../icons/src";
import { FileButton, Note, SIGNALS, post } from "../lib";

export function Sound({ state, refresh }) {
  // A chosen sound whose file has gone is forgotten here, or saving the other signal would be refused for it.
  const [sounds, setSounds] = useState(() => Object.fromEntries(Object.entries(state.config.sounds).filter(([, name]) => state.sound_names.includes(name))));
  const [note, setNote] = useState(null);

  const [naming, setNaming] = useState(null); // { name, to, error }: the sound being renamed, what is typed so far, and why it was refused
  if (!state.sound_names.length) return <p className="quiet">Sounds work on a Mac only for now.</p>;
  // The file is read here and sent to LightBridge, which keeps it in its own sounds folder.
  const rename = async () => {
    try {
      const { name } = await post("/sound-rename", { name: naming.name, to: naming.to });
      setSounds(Object.fromEntries(Object.entries(sounds).map(([signal, chosen]) => [signal, chosen === naming.name ? name : chosen])));
      setNaming(null);
      setNote({ text: `Renamed to "${name}".` });
      refresh();
    } catch (problem) {
      // Shown in the dialog, under the name: a note on the page would sit behind it.
      setNaming({ ...naming, error: problem instanceof TypeError ? "LightBridge is not running. Start it, then try again." : problem.message });
    }
  };
  const remove = async (name) => {
    try {
      await post("/sound-remove", { name });
      setSounds(Object.fromEntries(Object.entries(sounds).filter(([, chosen]) => chosen !== name)));
      setNote({ text: `Removed "${name}".` });
      refresh();
    } catch (problem) {
      setNote({ kind: "bad", title: "Not removed", text: problem instanceof TypeError ? "LightBridge is not running. Open LightBridge, then try again." : problem.message });
    }
  };
  const upload = async (file) => {
    try {
      if (file.size > 2 * 1024 * 1024) throw new Error("The file is too big: keep it under 2 MB.");
      const data = await new Promise((done, fail) => {
        const reader = new FileReader();
        reader.onload = () => done(reader.result.split(",")[1]);
        reader.onerror = () => fail(new Error("That file could not be read."));
        reader.readAsDataURL(file);
      });
      const { name } = await post("/sound-file", { name: file.name, data });
      await post("/sound", { name });
      setNote({ text: `Added "${name}". Choose it in any sound menu.` });
      refresh();
    } catch (problem) {
      setNote({ kind: "bad", title: "Not added", text: problem instanceof TypeError ? "LightBridge is not running. Open LightBridge, then choose the file again." : problem.message });
    }
  };

  // Choosing a sound saves it and plays it once, so you hear what you picked.
  const pick = async (signal, name) => {
    const next = { ...sounds };
    if (name) next[signal] = name; else delete next[signal];
    setSounds(next);
    try {
      await post("/config", { sounds: next });
      if (name) await post("/sound", { name });
      setNote({ text: "Saved." });
      refresh();
    } catch (problem) {
      setNote({ kind: "bad", title: "Not saved", text: problem instanceof TypeError ? "LightBridge is not running. Open LightBridge, then choose again." : problem.message });
    }
  };

  return (
    <>
      <div className="timing">
        {SIGNALS.map(([signal, label]) => (
          <Select key={signal} label={label} value={sounds[signal] || ""} onChange={(value) => pick(signal, value)}
            options={[{ value: "", label: "No sound" }, ...state.sound_names.map((name) => ({ value: name, label: name }))]} />
        ))}
      </div>
      <p className="quiet saved under-form" role="status">{note && !note.kind ? note.text : "Changes save by themselves."}</p>
      <Note note={note && note.kind ? note : null} />
      <h3>Your sounds</h3>
      <p>Add an MP3 file, up to 2 MB. It joins the list in every sound menu, here and under Projects. Renaming one keeps it chosen wherever it is used.</p>
      <ul className="rows">
        {state.own_sounds.map((name) => (
          <li key={name}>
            <span className="grow">{name}</span>
            <Button variant="ghost" size="sm" onClick={() => post("/sound", { name }).catch(() => {})}>Play</Button>
            <Button variant="ghost" size="sm" onClick={() => setNaming({ name, to: name })}>Rename</Button>
            <AlertDialog danger title={`Remove "${name}"?`} description="The file is deleted. This cannot be undone." confirmLabel="Remove" cancelLabel="Keep" onConfirm={() => remove(name)}
              trigger={<Button variant="ghost" size="sm" icon={<TrashIcon />} aria-label={`Remove ${name}`}>Remove</Button>} />
          </li>
        ))}
      </ul>
      <Dialog size="sm" open={!!naming} onOpenChange={(open) => open || setNaming(null)} title="Rename sound" description="It stays chosen wherever it is used."
        footer={<><Button variant="ghost" onClick={() => setNaming(null)}>Cancel</Button><Button type="submit" form="rename-sound" disabled={!naming?.to.trim() || naming.to === naming.name}>Save name</Button></>}>
        {naming && (
          <form id="rename-sound" onSubmit={(e) => { e.preventDefault(); rename(); }}>
            <TextField label="Name" value={naming.to} onChange={(e) => setNaming({ name: naming.name, to: e.target.value })} error={naming.error} maxLength={40} />
          </form>
        )}
      </Dialog>
      <div className="acts">
        <FileButton accept=".mp3,audio/mpeg" onFile={upload}>Choose an MP3</FileButton>
      </div>
    </>
  );
}
