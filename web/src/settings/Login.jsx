import { Button } from "../components/ui/button";
import { PowerIcon } from "../icons/src";
import { Note, post, useAction } from "../lib";

export function Login({ state, refresh }) {
  const { busy, note, run } = useAction(refresh);
  const set = (enable, text) => run(async () => { await post("/autostart", { enable }); return { kind: enable ? "ok" : "", text }; });
  if (!state.can_autostart) return <p>Starting by itself at login is only built for Mac so far. On this computer, start LightBridge yourself after each restart.</p>;
  return (
    <>
      <p>When this is on, LightBridge starts by itself every time you log in.</p>
      <div className="acts">
        {state.autostart ? (
          <Button variant="secondary" onClick={() => set(false, "Off. Start LightBridge yourself after a restart.")} loading={busy}>Stop starting with my Mac</Button>
        ) : (
          <Button icon={<PowerIcon />} onClick={() => set(true, "On. LightBridge starts by itself from your next login.")} loading={busy}>Start with my Mac</Button>
        )}
      </div>
      <Note note={note} />
    </>
  );
}
