<div align="center">

<img src="public/logos/app-logo.svg" alt="AI Coordinator logo: six gold fuel cells around a bright star, with one planet in orbit" width="160" />

# AI Coordinator

### ⚛️ Every AI account you own, in orbit around one core.

[![Latest release](https://img.shields.io/github/v/release/operations-t/ai-coordinator)](https://github.com/operations-t/ai-coordinator/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/operations-t/ai-coordinator/total)](https://github.com/operations-t/ai-coordinator/releases)
[![License](https://img.shields.io/github/license/operations-t/ai-coordinator)](LICENSE)
[![GitHub stars](https://img.shields.io/github/stars/operations-t/ai-coordinator?style=social)](https://github.com/operations-t/ai-coordinator/stargazers)
![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20Android-f3b646)
![Built with Tauri](https://img.shields.io/badge/built%20with-Tauri%202%20%2B%20Rust-3fa9f5)

**Muse, ChatGPT, Gemini, Claude and more — every account in one place, with group chat, a manager AI, PC control and sync. No browser-tab chaos.**

[**⬇️ Download the latest release**](https://github.com/operations-t/ai-coordinator/releases/latest) · [All releases](https://github.com/operations-t/ai-coordinator/releases) · [Report an issue](https://github.com/operations-t/ai-coordinator/issues)

<sub>Free & open source (Apache-2.0) · Tauri 2 + Rust + TypeScript · Nuclear + space design</sub>

</div>

---

## ⚛️ Nuclear meets space

A star is a fusion reactor, and the whole design follows from that. On the
Hub your current account burns as the core, inside a ring of gold fuel
cells, and the other accounts circle it like planets. Behind the app the
fuel lattice of a reactor rises and breaks up into stars.

Colours mean something: gold is the core, blue is for things you can press,
green is connected, amber needs attention and red is danger. There is a dark
theme (the default) and a light one, and under **Settings → Appearance** you
can change the accent colour or switch motion and effects off.

The theme lives in [`src/fusion.css`](src/fusion.css), the sky in
[`src/cosmos.ts`](src/cosmos.ts) and the orbits in
[`src/orbit_map.ts`](src/orbit_map.ts).

## ✨ Features

- **∞ Unlimited multi-AI hub** — run accounts across Muse, ChatGPT, Gemini,
  Claude, DeepSeek, Grok, Manus & Perplexity in one workspace.
- **💬 Group chat** — bring multiple AI accounts together in one conversation.
- **🧭 Manager AI** — a manager AI coordinates your other accounts and tasks.
- **📡 Broadcast & compare** — send one prompt to many accounts, compare
  answers side by side.
- **🖥️ PC control** — control your PC from the app as part of your AI workflow.
- **🗂️ Isolated containers** — every account gets its own isolated session
  storage with category tags.
- **🔄 Sync across devices** — encrypted LAN / WebDAV / self-hosted sync
  between desktop and Android.
- **🌐 Per-account proxies** — dedicated HTTP/HTTPS/SOCKS5 proxy per account.
- **🔒 Privacy PIN lock** — local PIN lock and encrypted local backups.
- **📱 Desktop + Android** — native Windows installer and Android APK,
  plus a Chrome browser-companion extension.

## ⬇️ Install

Download the Windows installer or Android APK from the
[**Releases page**](https://github.com/operations-t/ai-coordinator/releases/latest),
install it, sign in to your AI accounts, and start coordinating.

## 🚀 How it works

1. **Add your accounts** — sign in to each AI service inside AI Coordinator;
   every account stays in its own isolated container.
2. **Chat your way** — one account at a time, broadcast-and-compare, or a
   group chat coordinated by the manager AI.
3. **Stay in sync** — optionally sync your setup across PC and phone with
   encrypted LAN, WebDAV or a self-hosted server you control.

## 🔐 Privacy — your data stays yours

AI Coordinator is local-first: accounts, sessions and data stay on your
devices. **No sync, relay, telemetry, diagnostics or site-adapter server is
configured by default** — those features contact only a server *you*
configure at build time (see below); with nothing configured they contact
no server at all. Update checks point only at this repo's own GitHub
Releases. There are no ads and no extra sign-up.

## 🔧 Server configuration (env only, none by default)

| Build-time env var | Purpose |
| :--- | :--- |
| `APP_SERVER_URL` | Your sync/telemetry/diagnostics server base URL |
| `APP_RELAY_URL` | Your encrypted relay (Cloudflare Worker) URL |
| `APP_UPDATE_MANIFEST_URL` | Your update manifest (`latest.json`) URL |
| `APP_UPDATE_GITHUB_API_URL` | Your releases API URL (optional) |
| `APP_RELEASES_PAGE_URL` | Your releases page URL (optional) |
| `APP_FRONTEND_HOT_MANIFEST_URL` | Your frontend hot-update manifest URL (optional) |
| `APP_PRO_PUBLIC_KEY_B64` | Public key for signed site-adapter configs (optional) |
| `APP_COMMUNITY_QR_URL` | Your community QR config JSON URL (runtime, optional) |

See [`.env.example`](.env.example) — every value ships blank. A self-hosted
sync server (Docker/SQLite) is in [`sync-server/`](sync-server/), a
Cloudflare variant in [`sync-server-cf/`](sync-server-cf/), and the relay
worker in [`relay-worker/`](relay-worker/).

## 🛠️ Build from source

```bash
npm install
npm run tauri dev      # desktop dev
npm run tauri build    # desktop release build
npm run build          # frontend only (also regenerates icons)
```

Android: `npm run tauri android build` (Tauri Android toolchain).

App icons and bundled binary assets are **generated at build time** from
[`scripts/ai-coordinator-icons.json`](scripts/ai-coordinator-icons.json) by
`scripts/generate-icons.mjs` (runs automatically in `npm run dev` /
`npm run build`), so the repo stays text-only. Regenerate the logo and the
icon set with `python3 scripts/generate-app-icons.py` (needs Pillow).

Before every push: `cargo check` in `src-tauri/` and `npm run build` must
pass (see [`AGENTS.md`](AGENTS.md)).

## 🙏 Attribution & license

AI Coordinator is a rebranded, redesigned derivative of
[Headquarter by B-Tech](https://github.com/itsmebillah/headquarter),
itself a fork of
[Claude-Session-Manager](https://github.com/Denialzz/claude-session-manager)
by Denialzz. Thank you to the original authors and contributors — original
authorship of the upstream code remains theirs. See [`NOTICE`](NOTICE).

Licensed under the [Apache License 2.0](LICENSE).

---

**Keywords:** AI account manager, multiple ChatGPT accounts, multiple Claude
accounts, Gemini account manager, Muse AI manager, AI group chat, multi AI
chat, AI agent manager, switch AI accounts, AI coordinator, nuclear AI
console, free AI tools, Windows AI app, Android AI app, AI workspace.
