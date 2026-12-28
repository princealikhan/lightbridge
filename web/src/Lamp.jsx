import clipOff from "./assets/lamp-off.webp";
import clipWorking from "./assets/lamp-working.webp";
import clipNeedsYou from "./assets/lamp-needs-you.webp";
import clipFinished from "./assets/lamp-finished.webp";
import stillOff from "./assets/lamp-off-still.webp";
import stillWorking from "./assets/lamp-working-still.webp";
import stillNeedsYou from "./assets/lamp-needs-you-still.webp";
import stillFinished from "./assets/lamp-finished-still.webp";
import { NAMES, TRY_PROJECT } from "./lib";

// The character lamp, rendered in Blender: one looping clip per state.
// Each frame holds two pictures side by side: the lamp with its bulb dark, and only its light, in white.
// The page shows the first and pours the project's colour into the second, so one clip serves every colour.
export const CLIPS = { off: [clipOff, stillOff], thinking: [clipWorking, stillWorking], needs_permission: [clipNeedsYou, stillNeedsYou], finished: [clipFinished, stillFinished] };
Object.values(CLIPS).forEach(([clip]) => { new Image().src = clip; }); // fetched up front, so a change of state does not blink

// Half of a clip. Two of these on one clip stay in step, because a browser animates one image once.
export const Clip = ({ state, ...rest }) => (
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcSet={CLIPS[state][1]} />
    <img src={CLIPS[state][0]} alt="" {...rest} />
  </picture>
);
export function Lamp({ showing, bar, className = "", style, children, stageRef }) {
  const motion = !showing ? "" : showing.flashing ? "knocking" : "steady";
  return (
    <div ref={stageRef} className={`stage ${motion} ${className}`} style={{ "--glow": showing ? showing.color : "transparent", ...style }}>
      <div className="halo" />
      {children}
      <div className="stage-bar">{bar}</div>
      {/* Nothing running: the lamp switched off. Otherwise the drawing for the current state. */}
      <div className="art" role="img" aria-label={showing ? NAMES[showing.state] : "Off"}>
        <Clip state={showing ? showing.state : "off"} className="unlit" />
        {showing ? (
          <>
            {/* The light: the project's colour wherever the clip's right half is bright, white where it is brightest. */}
            <svg className="tint" aria-hidden="true">
              <filter id="tint" colorInterpolationFilters="sRGB">
                <feFlood floodColor={showing.color} />
                <feComposite in2="SourceGraphic" operator="in" result="colour" />
                <feComponentTransfer in="SourceGraphic" result="core"><feFuncA type="gamma" exponent="8" amplitude=".4" /></feComponentTransfer>
                <feMerge><feMergeNode in="colour" /><feMergeNode in="core" /></feMerge>
              </filter>
            </svg>
            <Clip state={showing.state} className="lit" />
          </>
        ) : (
          <span className="zzz" aria-hidden="true"><i>z</i><i>z</i><i>z</i></span>
        )}
      </div>
      <div className="caption" aria-live="polite">
        <strong>{showing ? NAMES[showing.state] : "Off"}</strong>
        <span>{!showing ? "Nothing is running." : showing.project === TRY_PROJECT ? "This is a test." : showing.project}</span>
      </div>
    </div>
  );
}
