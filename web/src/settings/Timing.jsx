import { useEffect, useRef, useState } from "react";
import { NumberInput } from "../components/ui/number-input";
import { Note, post } from "../lib";

export function Timing({ state, refresh }) {
  const [flash, setFlash] = useState(state.config.flash_seconds);
  const [green, setGreen] = useState(state.config.finished_hold_seconds);
  const [silent, setSilent] = useState(Math.round(state.config.session_ttl_seconds / 60));
  const [note, setNote] = useState(null);
  const edited = useRef(false);
  const edit = (set) => (value) => { edited.current = true; set(value); };

  // Saved a moment after the last change, like project colours: no Save button to forget.
  useEffect(() => {
    if (!edited.current) return;
    const wait = setTimeout(async () => {
      if ([flash, green, silent].some((v) => v === null)) return setNote({ kind: "bad", title: "Not saved yet", text: "Fill in all three numbers and it saves by itself." });
      try {
        await post("/config", { flash_seconds: flash, finished_hold_seconds: green, session_ttl_seconds: silent * 60 });
        setNote({ text: "Saved. It applies now." });
        refresh();
      } catch (problem) {
        setNote({ kind: "bad", title: "Not saved", text: problem instanceof TypeError ? "LightBridge is not running. Open LightBridge, then change something again." : problem.message });
      }
    }, 700);
    return () => clearTimeout(wait);
  }, [flash, green, silent]); // eslint-disable-line react-hooks/exhaustive-deps

  return (
    <>
      <div className="timing">
        <NumberInput label="Flash a permission alert for" unit="seconds" hint="0 keeps the bulb at full brightness, with no flashing. Otherwise it holds steady after this long." min={0} max={3600} value={flash} onValueChange={edit(setFlash)} />
        <NumberInput label="Stay green for" unit="seconds" hint="Once the work is done." min={0} max={600} value={green} onValueChange={edit(setGreen)} />
        <NumberInput label="Give up on a silent project after" unit="minutes" hint="If Claude Code crashes mid-task, the bulb stops glowing after this long." min={1} max={1440} value={silent} onValueChange={edit(setSilent)} />
      </div>
      <p className="quiet saved under-form" role="status">{note && !note.kind ? note.text : "Changes save by themselves."}</p>
      <Note note={note && note.kind ? note : null} />
    </>
  );
}
