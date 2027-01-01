# AI Coordinator agent rules

- Before every push, run `cargo check` in `src-tauri/` (and `npm run build` for frontend changes) and only push when it passes. No push on a red check.
- App icons and bundled binary assets are generated from `scripts/ai-coordinator-icons.json` by `scripts/generate-icons.mjs` (run automatically by `npm run build` / `npm run dev`). Do not commit the generated binaries.
- No server endpoint may default to a third-party/original-author server: sync, relay, telemetry and site-adapter servers are empty unless configured via the `APP_*` env vars (see `.env.example`). Updates default only to this repo's GitHub releases.
