# Changes

## Unreleased

- Group chat on Android now works with accounts that only have a website
  (ChatGPT, DeepSeek, Claude, Grok and others). The app opens the account's
  page out of sight, in that account's own profile and with its own proxy,
  sends the question, reads the answer and closes the page. At most two such
  pages are open at once (`group_page.rs`, `BackgroundPages.kt`).
- Fixed on computers too: the scripts that send a question to an account's
  page and read the answer had broken characters in them and did nothing.
  They are written anew, including attaching files, and a test checks that
  every one of them is valid.
- The instructions sent to the AIs in a group (roles, review, relay,
  commander, notebook) are complete sentences again.
- Error messages in the group chat say what happened and what to do, in
  English and Bengali. In a review, a step whose turn has not come shows
  "Waiting" instead of "Blocked", and the round goes on by itself once the
  failed answer arrives after Retry.
- Fixed: an account's own time zone is used on Android.

## 0.9.8

- New design: nuclear and space together. On the Hub the current account is a
  reactor core of gold fuel cells and the other accounts circle it like
  planets; the ring around each one shows the quota it has left. Behind the
  app a fuel lattice breaks up into stars. The code is in `src/fusion.css`
  (replaces `src/nuclear.css`), `src/cosmos.ts` and `src/orbit_map.ts`.
- Both themes are complete now, dark and light. A new install starts dark; a
  theme you already chose is kept.
- New accent colours. Whatever accent you pick, text on and around it stays
  readable (`src/accent.ts`).
- New logo and icon set. `scripts/generate-app-icons.py` (was
  `generate-nuclear-icons.py`) draws the SVG logos and every icon size from
  one description.
- The Android account screen and the browser extension's side panel use the
  same colours and shapes.
- Fixed: on phones the PIN lock covers the whole screen; the quote, copy and
  save buttons of group messages can be clicked, and phones show them under
  each message; warning and error colours show in the dark theme.

## AI Coordinator 0.1.0

- Initial AI Coordinator release: a rebranded, redesigned derivative of the
  upstream project credited in `NOTICE` (Apache-2.0). Functionality is kept
  similar — multi-AI account containers, group chat, manager AI,
  broadcast/compare, PC control, sync, per-account proxies and PIN lock for
  Windows and Android.
- New name and identity: AI Coordinator (`ai-coordinator`,
  `com.aicoordinator.app`), version reset to 0.1.0.
- New nuclear/futuristic design: reactor-black background, neon reactor
  green + cyan glow, amber warning accents, grid/scanline backdrop, angular
  clipped panels and a reactor-core logo (`src/nuclear.css`).
- Original-author endpoints removed: sync/relay/site-adapter servers default
  to empty (env-configurable only, see `.env.example`); update and hot-update
  checks point only at this repo's GitHub releases
  (`operations-t/ai-coordinator`). Community/donation QR content removed.
- New reactor/atom icon set generated into
  `scripts/ai-coordinator-icons.json`; generated binaries are materialized at
  build time by `scripts/generate-icons.mjs` and are not committed.
