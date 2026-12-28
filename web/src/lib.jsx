import { useEffect, useRef, useState } from "react";
import { Button } from "./components/ui/button";
import { AlertIcon, CheckCircleIcon, PlusIcon } from "./icons/src";

// What every view shares: the names of the states, talking to LightBridge, and saying what just happened.

export const NAMES = { thinking: "Thinking", needs_permission: "Waiting for your OK", finished: "Finished" };
// The folder's own name, from a Mac or a Windows path.
export const leaf = (path) => path.trim().split(/[\\/]/).filter(Boolean).pop();
export const TRY_PROJECT = "A test from this page";

export async function post(path, body) {
  const res = await fetch(path, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  if (!res.ok) throw new Error((await res.json().catch(() => ({}))).error || "LightBridge did not accept that");
  return res.status === 204 ? null : res.json();
}

/* What LightBridge knows, re-read every 1.5 seconds. `offline` is true while it cannot be reached. */
export function useLightBridge() {
  const [state, setState] = useState(null);
  const [offline, setOffline] = useState(false);
  const refresh = useRef(async () => {
    try {
      setState(await (await fetch("/setup")).json());
      setOffline(false);
    } catch {
      setOffline(true);
    }
  }).current;
  useEffect(() => {
    refresh();
    const timer = setInterval(refresh, 1500);
    return () => clearInterval(timer);
  }, [refresh]);
  return { state, offline, refresh };
}

/* A value remembered in this browser, for things only the person knows (what they have bought). */
export function useStored(key) {
  const [on, setOn] = useState(() => localStorage.getItem(key) === "1");
  return [on, (next) => { localStorage.setItem(key, next ? "1" : "0"); setOn(next); }];
}

/* One button press: disabled while it runs, and the outcome said in words next to it. */
export function useAction(refresh) {
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState(null);
  async function run(work) {
    setBusy(true);
    try {
      const result = await work();
      if (result) setNote(result);
    } catch (problem) {
      const notRunning = problem instanceof TypeError;
      setNote(notRunning
        ? { kind: "bad", title: "LightBridge is not running", text: "Open LightBridge, then try again." }
        : { kind: "bad", title: "That did not work", text: problem.message });
    }
    setBusy(false);
    refresh?.();
  }
  return { busy, note, setNote, run };
}

/* What just happened, said next to the button that caused it. Good and bad news get a marked box with an
   icon; a problem can carry a short list of things to check. Passing remarks stay as quiet text. */
export function Note({ note }) {
  if (!note) return null;
  if (!note.kind) return <p className="note" role="status">{note.text}</p>;
  return (
    <div className={`note box ${note.kind}`} role="status">
      {note.kind === "ok" ? <CheckCircleIcon size={18} /> : <AlertIcon size={18} />}
      <div>
        {note.title && <strong>{note.title}</strong>}
        {note.text && <p>{note.text}</p>}
        {note.checks && <ul>{note.checks.map((check) => <li key={check}>{check}</li>)}</ul>}
      </div>
    </div>
  );
}

export const span = (seconds) => (seconds < 60 ? "under a minute" : seconds < 3600 ? `${Math.floor(seconds / 60)} min` : `${Math.floor(seconds / 3600)} h ${Math.floor((seconds % 3600) / 60)} min`);
export const plural = (n, word) => `${n} ${word}${n === 1 ? "" : "s"}`;

// The browser's own file button cannot be styled, so a normal button opens the hidden chooser.
export function FileButton({ accept, children, disabled, onFile }) {
  const input = useRef();
  return (
    <>
      <Button variant="secondary" icon={<PlusIcon />} disabled={disabled} onClick={() => input.current.click()}>{children}</Button>
      <input ref={input} type="file" accept={accept} hidden onChange={(e) => { if (e.target.files[0]) onFile(e.target.files[0]); e.target.value = ""; }} />
    </>
  );
}

export const SIGNALS = [["needs_permission", "When Claude needs permission", "Sound when it needs you"], ["finished", "When Claude has finished", "Sound when finished"]];
