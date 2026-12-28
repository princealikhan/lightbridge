import { createIcon } from "../create-icon"

/** Find the bulb */
export const SearchIcon = createIcon("SearchIcon", () => (
  <>
    <circle cx="11" cy="11" r="6.5" fill="none" strokeWidth="1.75" strokeLinecap="round" strokeLinejoin="round" style={{ stroke: "var(--ic-line, currentColor)", strokeOpacity: "var(--ic-line-opacity, 1)" }} />
    <path d="M16 16l4.5 4.5" fill="none" strokeWidth="1.75" strokeLinecap="round" strokeLinejoin="round" style={{ stroke: "var(--ic-line, currentColor)", strokeOpacity: "var(--ic-line-opacity, 1)" }} />
  </>
))

export default SearchIcon
