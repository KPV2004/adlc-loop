# Journey format

The builder's `validate` function is the authoritative executable contract. This guide explains authoring; it is not a second schema implementation.

## Root and graph

Use `schemaVersion: 2`, nonempty `id` and `title`, optional `subtitle`, optional `install` (one-click copy command in the header), optional `repo` (`https://` repository link in the header), optional `platform` (`desktop-web` or `mobile`, the default for every screen), a `screens` object, and a `graph` with positive `width`/`height`, nonempty `nodes`, and `edges`.

Nodes have a unique CSS-safe `id` (start with a letter; then letters, digits, `_`, or `-`), `kind` (`screen`, `decision`, or `text`), `title`, nonnegative `x`/`y`, optional positive `width`, and optional `state`. A screen node also references a key in `screens` via `screen`.

Edges have `from`, `to`, and at least two `[x, y]` route points. Optional `label` requires `labelAt: [x, y]`. `tone` is `neutral` by default or `error` for an explicit failure/refusal. Coordinates are authored in canvas units; connectors do not automatically route around nodes.

The runnable flow outline (`assets/examples/flow-outline/journey.json` in the full skill install) intentionally has `screens: {}`. It demonstrates graph structure only and does not claim product verification. (If installed via the lightweight npm package without bundled examples, run `npx ui-journey-review init` to scaffold a starter outline.)

## Screens and provenance

Each screen uses a `title` and exactly two `variants`: `light` and `dark`. Optional `historical: true` and `versionLabel` identify old captures. Optional `platform` (`desktop-web` or `mobile`) overrides the journey's; with neither, a portrait light capture (taller than wide) is `mobile` and anything else is `desktop-web`. The platform sets the card shape: desktop web captures get 16px corners, mobile captures 32px, and in the screenshot detail only a mobile card scales its corners with the enlarged image. Both use smooth corners where the browser supports `corner-shape`. Each variant has:

| Field | Meaning |
| --- | --- |
| `src` | Local relative path beginning with `assets/`; PNG, JPEG, or WebP |
| `width`, `height` | Original image dimensions, before viewer scaling |
| `sha256` | SHA-256 of the actual file bytes |
| `provenance.sourceRevision` | Actual captured source/build identifier |
| `provenance.device` | Device or browser viewport description |
| `provenance.runtime` | Browser, simulator, or app runtime version |
| `provenance.locale` | Actual product locale |
| `provenance.captureDate` | Actual capture date, preferably with time zone |
| `provenance.fixture` | Boolean: whether this is fixture evidence |
| `provenance.theme` | Exactly the containing variant's theme |

External URLs, absolute image paths, traversal, missing assets, and checksum mismatches are rejected. The builder does not inspect pixels, verify image dimensions, authenticate provenance, or judge whether a screenshot actually depicts the declared state. Check these before export. Do not put private absolute paths or account identifiers into public provenance.

See `assets/examples/viewer-walkthrough/journey.json` in the full skill install (or in the repository) for a complete screen-based example using real browser captures of this viewer itself.

## Optional branches

Each `branches[]` entry has a unique `id`, `from` referencing a main-graph **screen** node, nonempty `title` and `action`, `bounds: {x, y, width, height}`, nonempty `nodes`, and `edges`.

Branch nodes use global canvas coordinates. Branch edges can reference their own nodes or main nodes, but cannot depend on another collapsed branch. Main edges cannot refer to hidden branch nodes. An optional `hotspot: [x, y, width, height]` uses percentages within the source screenshot, stays within 0–100, and corresponds to a real action region; omit it when no such region exists.

`nodeAliases` optionally maps old links or short names to actual node IDs. `?node=ID` locates a node, fitting it to the available window, and expands its containing branch when needed. `?detail=ID` opens that screenshot enlarged.

## Concise layout spec (`scripts/layout.py`)

Instead of hand-computing PNG/JPEG/WebP dimensions, SHA-256 hashes, pixel coordinates, and branch bounds, you can author a concise spec JSON and run `python3 "$SKILL_DIR/scripts/layout.py" spec.json --output journey.json --build site` (or `npx ui-journey-review layout spec.json --output journey.json --build site` in npm projects):

- `schemaVersion` may be omitted in `spec.json` (`layout.py` always emits `schemaVersion: 2`).
- Put shared capture metadata under top-level `defaultProvenance` (everything except `theme`, which is filled automatically for `light` and `dark`); `layout.py` merges it into every variant and strips `defaultProvenance` from the emitted v2 `journey.json`.
- Under `screens.<key>.variants.{light,dark}`, provide only `src` (and optional per-variant `provenance` overrides); `width`, `height`, and `sha256` are computed automatically from disk.
- Put main-spine nodes in top-level `nodes` without `x`/`y`, optionally using `nextLabel` on a node to label the auto-routed edge to the next spine node (or supply `edges` without `points`).
- Put branches in `branches[]` without `bounds`, node `x`/`y`, or edge `points`; `layout.py` places sibling branches below the spine with guaranteed zero horizontal overlap. When a branch omits `edges`, `layout.py` connects `from` to its first node and chains consecutive branch nodes (honoring `nextLabel` on branch nodes and stripping it from emitted JSON).

```json
{
  "id": "checkout-flow",
  "title": "Checkout Flow Review",
  "subtitle": "Light & Dark captures",
  "platform": "desktop-web",
  "defaultProvenance": {
    "sourceRevision": "abc1234",
    "device": "Chrome 1280x820",
    "runtime": "Chromium 135",
    "locale": "en",
    "captureDate": "2026-12-15T12:00:00Z",
    "fixture": false
  },
  "screens": {
    "cart": {
      "title": "Cart",
      "variants": {
        "light": { "src": "assets/cart-light.png" },
        "dark": { "src": "assets/cart-dark.png" }
      }
    },
    "confirm": {
      "title": "Order confirmed",
      "variants": {
        "light": { "src": "assets/confirm-light.png" },
        "dark": { "src": "assets/confirm-dark.png" }
      }
    },
    "declined": {
      "title": "Card declined",
      "variants": {
        "light": { "src": "assets/declined-light.png" },
        "dark": { "src": "assets/declined-dark.png" }
      }
    }
  },
  "nodes": [
    { "id": "cart", "kind": "screen", "screen": "cart", "title": "Review cart", "nextLabel": "Pay" },
    { "id": "confirm", "kind": "screen", "screen": "confirm", "title": "Confirmed" }
  ],
  "branches": [
    {
      "id": "payment-error",
      "from": "cart",
      "title": "Payment error & retry",
      "action": "Card declined",
      "nodes": [
        { "id": "declined", "kind": "screen", "screen": "declined", "title": "Declined", "nextLabel": "Retry" },
        { "id": "retry-ok", "kind": "text", "title": "Retry succeeds", "state": "Returns to confirmation" }
      ]
    }
  ]
}
```

## Viewer state

`journey.js` keeps each piece of canvas state with one owner; journey data never patches it from outside.

- **Canvas view.** Without a `?node=` or `?detail=` link the canvas opens at 100% from its top-left corner. Fit to screen shows the whole canvas, centred when narrower than the window, and keeps fitting as the window resizes until the reader zooms or pans. Zoom in/out and pinch stop following the window.

- **Screenshot detail.** Opening a screenshot morphs the canvas card via Shared-Element Spring FLIP into the full-window viewer and pushes one history entry (`?detail=ID`). The left rotary focus wheel scrubs smoothly across all screens (main-path screens followed by branch screens) via scroll, drag, click, or arrow keys; Prev, Next, and the wheel replace `?detail=` within that one entry. Escape, backdrop click, downward swipe-to-dismiss, browser Back, and trackpad swipe all reverse-FLIP back to the canvas card, restore view & focus, and remove the entry.
- **Camera & pan gesture.** The canvas runs on a GPU-composited 2D virtual camera (`matrix(scale, 0, 0, scale, x, y)`) with generous soft elastic bounds (rubber-band resistance and analytical spring-back) so dragging works freely even when fitted to screen. Drag from blank canvas or from a screenshot (or hold Space / middle-mouse anywhere); a click or keyboard activation still enlarges screenshots, and a drag never does. Fast flicks glide with exponential deceleration inertia and can be caught mid-flight without accidentally opening a screenshot. Multi-touch supports 1-finger panning and 2-finger pinch-zoom + pan with seamless 2-to-1 finger handoff. Releasing anywhere, a move with no button pressed (the release happened outside the page), window blur, page hide, and opening a detail all end an active gesture, so hovering never moves the canvas.
- **Zoom, navigation & flight.** Two-finger trackpad scroll and mouse wheel pan the canvas in 2D (`Shift + wheel` pans horizontally). Ctrl/Command + wheel, trackpad pinch, touch pinch, and Safari gesture events zoom the canvas anchored to the pointer anywhere on the page; discrete wheel steps and zoom buttons animate with focal-locked log-space springs. Fit to screen, branch expand/collapse, deep links, and empty-canvas double-click fly along a van Wijk & Nuij hyperbolic geodesic trajectory (skipped under `prefers-reduced-motion: reduce`). Keyboard navigation supports Arrow keys (`Shift` for larger steps), `+`/`-`, `1` (100%), `0` (Fit), `M` (Minimap), `⌘K`/`/` (Quick-Jump Palette), and Spacebar hand panning. While a detail is open, pinch/Ctrl+wheel and double-click magnify only its screenshot with drag-to-pan inside the frame, and reset when the detail closes or changes. The page itself is never zoomed, so the header and zoom controls stay in view after a detail closes.

## Output and limits

Export includes `index.html`, `journey-data.js`, `journey.js`, `journey.css`, `mona-sans.woff2`, referenced images, and `build-manifest.json`. The manifest records input/runtime hashes and the number of distinct copied asset paths. Serve the entire directory together. No backend, analytics, remote font requests, or dependency installation is required; Mona Sans (SIL OFL-1.1) is bundled locally inside the export.

Use only trusted, locally authored JSON and dedicated output folders without symlinks. This CLI is not a hardened service for untrusted uploads. Files already in an output folder are not pruned; create a fresh directory before publishing so older assets cannot leak into a new review.
