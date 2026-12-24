# Icons

SVG exports of every Lucide icon currently imported by the original web app, generated from the project's installed `lucide-react` 1.94.0 via `react-dom/server` `renderToStaticMarkup` (24×24 viewBox, `stroke="currentColor"`, `stroke-width="2"`).

- 61 files, named by the kebab-case Lucide slug (`circle.svg`, `circle-check.svg`, `columns-3.svg`, …).
- License: ISC — see `LICENSE.txt` (copied from the `lucide-react` package).
- Usage in Iced: load with the `svg` widget at 14–20 px; stroke color follows `currentColor` and should be tinted through the widget style color from the `theme` module.
- The two task status icons are `circle.svg` (incomplete) and `circle-check.svg` (completed); the 30 list icons come from the same set.
- If a new icon is needed, add it to the web app first or copy the matching SVG from Lucide (https://lucide.dev) using the same 24×24 stroke format.