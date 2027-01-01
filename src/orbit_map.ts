/**
 * The Fusion Core and the orbit map.
 *
 * A star is a fusion reactor, and an atom is drawn like a solar system, so one
 * drawing does both jobs: a core of 18 gold hexagons (a reactor's fuel
 * assemblies, and the mirror of the James Webb telescope) with the accounts
 * circling it. Every mark carries data:
 *   - lit cells in the core  = share of accounts that are signed in
 *   - what sits in the core  = the account in use
 *   - ring around a logo     = quota left on that account
 *   - dashed outer orbit     = accounts that need a new sign-in
 */

import { escapeHtml } from "./i18n";

export interface OrbitItem {
  label: string;
  title: string;
  badgeHtml: string;
  /** Ready-escaped data-* hook that says what a click does. */
  attrs: string;
  signedIn: boolean;
  /** Percent of quota left, or null when the platform does not report it. */
  fuel: number | null;
  ghost?: boolean;
}

// ---------------------------------------------------------------------------
// Atom: one account as a nucleus (its logo) with a fuel ring
// ---------------------------------------------------------------------------

export function renderAtom(badgeHtml: string, signedIn: boolean, fuel: number | null): string {
  const left = signedIn && fuel !== null ? Math.min(100, Math.max(0, fuel)) : null;
  const level = !signedIn ? "away" : left === null ? "steady" : left <= 0 ? "out" : left <= 15 ? "low" : "ok";
  return `
    <span class="fx-atom is-${level}" style="--fuel:${((left ?? 12.5) / 100).toFixed(3)}" aria-hidden="true">
      <svg class="fx-atom-ring" viewBox="0 0 48 48">
        <circle class="fx-atom-track" cx="24" cy="24" r="22" />
        ${left ? `<circle class="fx-atom-fuel" cx="24" cy="24" r="22" pathLength="100" stroke-dasharray="${left} 100" />` : ""}
      </svg>
      <span class="fx-atom-nucleus">${badgeHtml}</span>
      <span class="fx-atom-electron"></span>
    </span>`;
}

// ---------------------------------------------------------------------------
// Fusion Core: 18 hexagons around an empty centre
// ---------------------------------------------------------------------------

const CELL_R = 22;

const CORE_CELLS = (() => {
  const cells: Array<{ x: number; y: number; ring: number; turn: number; tone: number }> = [];
  for (let q = -2; q <= 2; q += 1) {
    for (let r = -2; r <= 2; r += 1) {
      const ring = Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r));
      if (ring === 0 || ring > 2) continue;
      const x = 1.5 * CELL_R * q;
      const y = Math.sqrt(3) * CELL_R * (r + q / 2);
      const turn = (Math.atan2(x, -y) / (2 * Math.PI) + 1) % 1;
      cells.push({ x, y, ring, turn, tone: (q * 2 + r * 3 + 12) % 4 });
    }
  }
  // Ignition order: inner ring first, then clockwise from the top.
  return cells.sort((a, b) => a.ring - b.ring || a.turn - b.turn);
})();

const HEX_POINTS = Array.from({ length: 6 }, (_, i) => {
  const a = (Math.PI / 3) * i;
  return [Math.cos(a) * CELL_R * 0.84, Math.sin(a) * CELL_R * 0.84] as const;
});

/** `share` is 0..1: how much of the core is lit. */
export function renderFusionCore(share: number, centreHtml = ""): string {
  const lit = share <= 0 ? 0 : Math.max(1, Math.round(Math.min(1, share) * CORE_CELLS.length));
  const cells = CORE_CELLS.map((c, i) => {
    const points = HEX_POINTS.map(([dx, dy]) => `${(c.x + dx).toFixed(1)},${(c.y + dy).toFixed(1)}`).join(" ");
    return `<polygon class="fx-cell ${i < lit ? `is-lit t${c.tone}` : ""}" points="${points}" />`;
  }).join("");
  return `
    <span class="fx-core ${lit > 0 ? "is-burning" : ""}" aria-hidden="true">
      <svg viewBox="-100 -100 200 200">${cells}</svg>
      <span class="fx-core-star">${centreHtml}</span>
    </span>`;
}

// ---------------------------------------------------------------------------
// Orbit map
// ---------------------------------------------------------------------------

const MAX_LIVE = 10;
const MAX_AWAY = 5;

/** Radii as a share of the outermost orbit, by number of orbits. */
const ORBIT_RADII: Record<number, number[]> = { 1: [0.9], 2: [0.66, 1], 3: [0.58, 0.8, 1] };

/**
 * Where on its orbit an account sits, in turns. All orbits share one grid of
 * slots and turn together, and every second orbit is shifted by half a slot, so
 * neighbours never pass close to each other.
 */
function slotPhase(ring: number, index: number, count: number, slots: number): number {
  return (Math.round((index * slots) / count) + (ring % 2) / 2) / slots;
}

function moreItem(hidden: number): OrbitItem {
  return {
    label: "More",
    title: `${hidden} more in the account list`,
    badgeHtml: `<span class="ph-brand-badge fx-more">+${hidden}</span>`,
    attrs: `data-ph-action="goto-accounts"`,
    signedIn: true,
    fuel: null,
  };
}

/** Keeps the drawing readable with any number of accounts. */
function capped(items: OrbitItem[], max: number): OrbitItem[] {
  return items.length <= max ? items : [...items.slice(0, max - 1), moreItem(items.length - max + 1)];
}

export function renderOrbitMap(core: OrbitItem | null, others: OrbitItem[], share: number, coreCaption: string): string {
  const live = capped(others.filter((o) => o.signedIn || o.ghost), MAX_LIVE);
  const away = capped(others.filter((o) => !o.signedIn && !o.ghost), MAX_AWAY);
  const orbits: Array<{ items: OrbitItem[]; dashed: boolean }> = [];
  if (live.length > 6) {
    const inner = Math.floor(live.length / 2);
    orbits.push({ items: live.slice(0, inner), dashed: Boolean(live[0].ghost) });
    orbits.push({ items: live.slice(inner), dashed: Boolean(live[0].ghost) });
  } else if (live.length > 0) {
    orbits.push({ items: live, dashed: Boolean(live[0].ghost) });
  }
  if (away.length > 0) orbits.push({ items: away, dashed: true });
  const radii = ORBIT_RADII[Math.max(1, orbits.length)];
  const slots = Math.max(...orbits.map((o) => o.items.length));

  const rings = (orbits.length > 0 ? orbits : [{ dashed: true }])
    .map((o, i) => `<span class="fx-orbit ${o.dashed ? "is-dashed" : ""}" style="--f:${radii[i]}"></span>`)
    .join("");
  const bodies = orbits
    .map((o, ring) =>
      o.items
        .map((item, i) => {
          const phase = slotPhase(ring, i, o.items.length, slots);
          return `
            <button class="fx-body ${item.ghost ? "is-ghost" : ""}" ${item.attrs} data-phase="${phase.toFixed(4)}" style="--f:${radii[ring]};${bodyPosition(phase)}" title="${escapeHtml(item.title)}" type="button">
              ${renderAtom(item.badgeHtml, item.signedIn || Boolean(item.ghost), item.fuel)}
              <span class="fx-body-name">${escapeHtml(item.label)}</span>
            </button>`;
        })
        .join("")
    )
    .join("");
  const reactor = renderFusionCore(share, core?.badgeHtml ?? "");
  const centre = core
    ? `<button class="fx-centre" ${core.attrs} title="${escapeHtml(core.title)}" type="button">${reactor}<span class="fx-centre-name">${escapeHtml(core.label)}</span></button>`
    : `<span class="fx-centre" role="img" aria-label="${escapeHtml(coreCaption)}">${reactor}</span>`;
  return `<div class="fx-map orbits-${Math.max(1, orbits.length)}" role="group" aria-label="${escapeHtml(coreCaption)}"><div class="fx-sky">${rings}${centre}${bodies}</div></div>`;
}

// ---------------------------------------------------------------------------
// Motion
// ---------------------------------------------------------------------------

const TURN_MS = 260_000; // one slow revolution
const FRAME_MS = 32;

// Kept here, not in the DOM: the page is rebuilt on every state change and the
// orbits must carry on from where they were.
let turn = 0.05;
let frame = 0;
let lastTick = 0;
let placedMap: Element | null = null;
let placedBodies: HTMLElement[] = [];

function bodyPosition(phase: number): string {
  const a = (turn + phase) * 2 * Math.PI;
  return `--fx-c:${Math.cos(a).toFixed(4)};--fx-s:${Math.sin(a).toFixed(4)}`;
}

const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");

function mustStandStill(): boolean {
  const { reduceMotion, perfMode } = document.documentElement.dataset;
  return (
    reducedMotion.matches ||
    reduceMotion === "true" ||
    perfMode === "true" ||
    document.hidden ||
    // Nobody is looking: the window is in the background, or an embedded AI site has focus.
    !document.hasFocus()
  );
}

function tick(now: number): void {
  frame = 0;
  const map = document.querySelector(".fx-map");
  if (!map || mustStandStill()) return;
  frame = requestAnimationFrame(tick);
  const elapsed = now - lastTick;
  if (elapsed < FRAME_MS) return;
  lastTick = now;
  // Hold still while someone aims at an account.
  if (map.matches(":hover, :focus-within")) return;
  turn = (turn + Math.min(elapsed, 100) / TURN_MS) % 1;
  if (map !== placedMap) {
    placedMap = map;
    placedBodies = Array.from(map.querySelectorAll<HTMLElement>(".fx-body"));
  }
  for (const body of placedBodies) {
    const a = (turn + Number(body.dataset.phase)) * 2 * Math.PI;
    body.style.setProperty("--fx-c", Math.cos(a).toFixed(4));
    body.style.setProperty("--fx-s", Math.sin(a).toFixed(4));
  }
}

/** Call after every render. Starts the loop only when a map is on screen; the loop ends itself. */
export function syncOrbitMotion(): void {
  if (frame || !document.querySelector(".fx-map") || mustStandStill()) return;
  lastTick = performance.now();
  frame = requestAnimationFrame(tick);
}

window.addEventListener("focus", syncOrbitMotion);
document.addEventListener("visibilitychange", syncOrbitMotion);
reducedMotion.addEventListener("change", syncOrbitMotion);
