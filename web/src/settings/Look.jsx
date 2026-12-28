import { Button } from "../components/ui/button";
import { MoonIcon, SunIcon } from "../icons/src";

export function Look({ theme, flip }) {
  return (
    <div className="acts">
      <Button variant={theme === "light" ? "primary" : "secondary"} icon={<SunIcon />} aria-pressed={theme === "light"} onClick={() => theme !== "light" && flip()}>Light</Button>
      <Button variant={theme === "dark" ? "primary" : "secondary"} icon={<MoonIcon />} aria-pressed={theme === "dark"} onClick={() => theme !== "dark" && flip()}>Dark</Button>
    </div>
  );
}
