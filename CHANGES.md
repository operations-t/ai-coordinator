# Changes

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
