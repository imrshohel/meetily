# Meetily — UI Mockups

Faithful reproductions of the current app UI, rebuilt from the real React/Tailwind components
(not screenshots). **This is the design sandbox: prototype new features here, then port the
approved design back into the production code** — so design iteration never risks the app.

## ⭐ `app.html` — the interactive prototype (start here)

A single, self-contained, **fully clickable & connected** mockup driven by demo data:

- **Navigate** the sidebar, **open any meeting** (data-driven detail view), go to **Settings**
  with **working tabs**, toggle the sidebar, pin summary languages, search meetings.
- **Simulate a recording** — Start Recording streams a live transcript with a timer, Stop
  auto-creates a new meeting and opens it.
- **Onboarding** shows on first load (Continue to dismiss).

### How to extend it (the "update the mockup, not the code" workflow)

`app.html` is **data-driven** so most changes are edits to data, not markup:

- **Add a meeting** → push an object onto `DEMO.meetings` (id, title, date, transcript[], summary{}).
- **Add a settings field** → edit `settingsBody()` (one `case` per tab) or add a tab to `SETTINGS_TABS`.
- **Add a new screen** → write a `viewX()` render function, add a `case` in `renderMain()`, and a
  `data-action` to reach it (handled in the single document click listener).
- **New interaction** → add `data-action="..."` to an element + a branch in the click handler.

All logic lives in the one `<script>` at the bottom, organized as: `IC` (icons) → `DEMO` (data) →
`state` → view render functions → router → event handlers. Header comment explains the layout.

## Static single-screen references

Pixel-reference reproductions of one screen each (no interactivity):

| File | Screen | Source components reproduced |
|---|---|---|
| `index.html` | Gallery / launcher (links to `app.html` + the statics) | — |
| `home.html` | Home / live recording | `app/page.tsx`, `app/_components/*`, `components/Sidebar/*`, `components/MainContent/*` |
| `meeting-details.html` | Meeting details (summary + transcript) | `app/meeting-details/*`, `components/AISummary/*`, `components/BlockNoteEditor/*` |
| `settings.html` | Settings (tabs) | `app/settings/page.tsx` + tab components |
| `onboarding.html` | First-run onboarding | `components/onboarding/*` |
| `previews/*.png` | Rendered screenshots (used by the gallery) | — |

## Design system (extracted from the real code)

- **Theme:** shadcn "neutral" — background `#fff`, foreground near-black, surfaces
  (`muted`/`secondary`/`accent`) `#f5f5f5`, borders `#e5e5e5`, muted text `#737373`,
  `bg-primary` near-black `#171717`, `destructive` red-500, `tertiary` `#64748b`.
- **Radius:** `--radius: 0.5rem`. **Font:** Source Sans 3. Custom scrollbar + `fade-in` animations.
- Tokens/config mirror `frontend/tailwind.config.js` + `frontend/src/app/globals.css` exactly.

## How to view

Open any `.html` file directly in a browser (double-click or drag into a tab).

> ⚠️ To render with the app's *exact* tokens, the files load **Tailwind via CDN** and
> **Source Sans 3 via Google Fonts**, so they need an internet connection when opened.
> Ask for a **fully self-contained** variant (inlined CSS, no CDN) if you need offline /
> shareable / publishable files.

## How to edit

Each file has a `<head>` "harness" containing the exact `tailwind.config` and CSS variables.
The markup uses the same Tailwind utility classes as the app, so changes translate 1:1 back
into the React components. Icons are inline `lucide` SVGs.

## Fidelity

Every screen was rendered in a real browser and visually verified against the app's component
code. Sample data is consistent across screens ("Weekly Product Sync", etc.).

*Generated 2026-07-16 from a verified per-screen reproduction pass. See `docs/FEATURE_ANALYSIS.md`
for the feature/code reference these mockups pair with.*
