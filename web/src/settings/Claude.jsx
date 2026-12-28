import { Button } from "../components/ui/button";
import { PlugIcon } from "../icons/src";
import { Note, post, useAction } from "../lib";

export function Connect({ state, refresh }) {
  const { busy, note, run } = useAction(refresh);
  const set = (install, text) => run(async () => { await post("/hooks", { install }); return { kind: install ? "ok" : "", text }; });
  return (
    <>
      <p>Connecting adds a few lines to Claude Code's settings file and keeps a copy of the file as it was.</p>
      {state.hooks_installed && !state.hooks_current && <p>This version of LightBridge can also show each session's sub-agents. Update the connection to see them.</p>}
      <div className="acts">
        {state.hooks_installed && !state.hooks_current && (
          <Button icon={<PlugIcon />} onClick={() => set(true, "Updated. Open a new Claude Code session for it to take effect.")} loading={busy}>Update the connection</Button>
        )}
        {state.hooks_installed ? (
          <Button variant="secondary" onClick={() => set(false, "Disconnected. Claude Code no longer reports to LightBridge.")} loading={busy}>Disconnect Claude Code</Button>
        ) : (
          <Button icon={<PlugIcon />} onClick={() => set(true, "Connected. Open a new Claude Code session for it to take effect.")} loading={busy}>Connect Claude Code</Button>
        )}
      </div>
      <Note note={note} />
    </>
  );
}
