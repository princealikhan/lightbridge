import { createIcon } from "../create-icon"

/** Start with your Mac */
export const PowerIcon = createIcon("PowerIcon", () => (
  <>
    <path d="M12 3.5v8" fill="none" strokeWidth="1.75" strokeLinecap="round" strokeLinejoin="round" style={{ stroke: "var(--ic-line, currentColor)", strokeOpacity: "var(--ic-line-opacity, 1)" }} />
    <path d="M7.3 6.8a7.5 7.5 0 1 0 9.4 0" fill="none" strokeWidth="1.75" strokeLinecap="round" strokeLinejoin="round" style={{ stroke: "var(--ic-line, currentColor)", strokeOpacity: "var(--ic-line-opacity, 1)" }} />
  </>
))

export default PowerIcon
