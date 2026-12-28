import { useState } from "react";
import { Checkbox } from "../components/ui/checkbox";
import { Select } from "../components/ui/select";
import { useStored } from "../lib";

// Where to buy, by country. The tiles are each shop's colour and initial, not its logo: logos are trademarks we may not ship.
// Nearly every link is a search on that shop, so it keeps working when a product page moves.
const q = encodeURIComponent("Philips WiZ smart bulb colour");
const amazon = (site) => ({ name: "Amazon", bg: "#FF9900", ink: "#1F1F1F", href: `https://www.amazon.${site}/s?k=${q}` });
const shop = (name, bg, ink, href) => ({ name, bg, ink, href });
// zones: the start of the computer's time zone name, used only to guess the country the first time.
const PLACES = [
  { id: "in", name: "India", bulb: "E27", zones: ["Asia/Kolkata", "Asia/Calcutta"], shops: [shop("Blinkit", "#F8CB46", "#1F1F1F", "https://blinkit.com/prn/x/prid/524161"), amazon("in"), shop("Flipkart", "#2874F0", "#FFFFFF", `https://www.flipkart.com/search?q=${q}`)] },
  { id: "us", name: "United States", bulb: "A19, with an E26 base", zones: ["America/"], shops: [amazon("com"), shop("Walmart", "#0071DC", "#FFFFFF", `https://www.walmart.com/search?q=${q}`), shop("Target", "#CC0000", "#FFFFFF", `https://www.target.com/s?searchTerm=${q}`)] },
  { id: "uk", name: "United Kingdom", bulb: "E27, or B22 for a bayonet holder", zones: ["Europe/London"], shops: [amazon("co.uk"), shop("Argos", "#D42114", "#FFFFFF", "https://www.argos.co.uk/search/wiz-smart-bulb/")] },
  { id: "de", name: "Germany", bulb: "E27", zones: ["Europe/Berlin", "Europe/Vienna", "Europe/Zurich"], shops: [amazon("de"), shop("MediaMarkt", "#DF0000", "#FFFFFF", `https://www.mediamarkt.de/de/search.html?query=${q}`)] },
  { id: "fr", name: "France", bulb: "E27", zones: ["Europe/Paris"], shops: [amazon("fr"), shop("Leroy Merlin", "#78BE20", "#1F1F1F", `https://www.leroymerlin.fr/recherche?q=${q}`)] },
  { id: "es", name: "Spain", bulb: "E27", zones: ["Europe/Madrid"], shops: [amazon("es")] },
  { id: "it", name: "Italy", bulb: "E27", zones: ["Europe/Rome"], shops: [amazon("it")] },
  { id: "nl", name: "Netherlands and Belgium", bulb: "E27", zones: ["Europe/Amsterdam", "Europe/Brussels"], shops: [amazon("nl"), shop("bol", "#0000A4", "#FFFFFF", `https://www.bol.com/nl/nl/s/?searchtext=${q}`)] },
  { id: "ae", name: "United Arab Emirates", bulb: "E27", zones: ["Asia/Dubai", "Asia/Muscat", "Asia/Qatar", "Asia/Bahrain", "Asia/Kuwait"], shops: [amazon("ae"), shop("Noon", "#FEEE00", "#1F1F1F", `https://www.noon.com/uae-en/search/?q=${q}`)] },
  { id: "sa", name: "Saudi Arabia", bulb: "E27", zones: ["Asia/Riyadh"], shops: [amazon("sa"), shop("Noon", "#FEEE00", "#1F1F1F", `https://www.noon.com/saudi-en/search/?q=${q}`)] },
  { id: "au", name: "Australia", bulb: "E27, or B22 for a bayonet holder", zones: ["Australia/"], shops: [amazon("com.au"), shop("Bunnings", "#0D5257", "#FFFFFF", `https://www.bunnings.com.au/search/products?q=${q}`)] },
  { id: "other", name: "Somewhere else", bulb: "E27 in most countries", zones: [], shops: [shop("Search the web", "#5F6368", "#FFFFFF", `https://www.google.com/search?q=${q}+buy`)] },
];
export const placeFor = (zone) => (PLACES.find((place) => place.zones.some((start) => zone.startsWith(start))) || PLACES[PLACES.length - 1]).id;

export function Buy({ bulb, lamp }) {
  // The country is guessed once from the computer's time zone, then remembered as chosen.
  const [at, setAt] = useState(() => localStorage.getItem("buy-place") || placeFor(Intl.DateTimeFormat().resolvedOptions().timeZone || ""));
  const place = PLACES.find((p) => p.id === at) || PLACES[PLACES.length - 1];
  const choose = (id) => { localStorage.setItem("buy-place", id); setAt(id); };
  return (
    <>
      <div className="parts">
        <Checkbox
          variant="card"
          checked={bulb[0]}
          onChange={(e) => bulb[1](e.target.checked)}
          label="Philips WiZ colour smart bulb"
          description="The box must say WiZ, Wi-Fi and colour. Not Philips Hue, and not a white-only bulb."
        />
        <Checkbox
          variant="card"
          checked={lamp[0]}
          onChange={(e) => lamp[1](e.target.checked)}
          label="A lamp the bulb screws into"
          description="The wide screw-in kind: E27 in India and Europe, E26 in the US. If your holder is push-and-twist (B22), add a B22-to-E27 adapter."
        />
      </div>
      <p>You also need a phone, once, to put the bulb on your Wi-Fi.</p>
      <aside className="shops" aria-label="Where to buy the bulb">
        <div className="where">
          <Select size="sm" label="Where to buy the bulb" value={place.id} onChange={choose} options={PLACES.map(({ id, name }) => ({ value: id, label: name }))} />
        </div>
        <div>
          <span className="quiet">Look for the {place.bulb} bulb.</span>
          {place.shops.map((shop) => (
            <a key={shop.name} href={shop.href} target="_blank" rel="noopener" title={`Search ${shop.name} (opens in your browser)`}>
              <span className="tile" style={{ background: shop.bg, color: shop.ink }} aria-hidden="true">{shop.name[0]}</span>
              {shop.name}
            </a>
          ))}
        </div>
      </aside>
    </>
  );
}

export function Parts() {
  const bulb = useStored("part-bulb");
  const lamp = useStored("part-lamp");
  return <Buy bulb={bulb} lamp={lamp} />;
}
