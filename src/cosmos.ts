/**
 * Backdrop: one canvas behind the whole app.
 *
 * At the bottom it is a reactor's fuel lattice (tight hexagons). Going up, each
 * cell shrinks and drifts off the grid until only a point of light is left, so
 * the lattice becomes the star field. Dark theme draws light on space; light
 * theme draws ink on paper, like a printed star chart.
 *
 * It lives outside #app because #app is rebuilt on every state change. It is
 * drawn once per size or theme change and never animates, so it costs nothing
 * while the app is idle.
 */

const CANVAS_ID = "cosmos";
const CELL = 30; // hexagon corner radius in CSS px
const SQRT3 = Math.sqrt(3);

interface Ink {
  sky: [string, string, string];
  glow: string;
  cell: string;
  cellAlpha: number;
  cellFill: string;
  star: string;
  starWarm: string;
  starAlpha: number;
}

const INKS: Record<"dark" | "light", Ink> = {
  dark: {
    sky: ["#04060f", "#070b1a", "#08142b"],
    glow: "rgba(64, 158, 255, 0.20)",
    cell: "118, 178, 255",
    cellAlpha: 0.2,
    cellFill: "88, 196, 255",
    star: "208, 224, 255",
    starWarm: "255, 214, 140",
    starAlpha: 1,
  },
  light: {
    sky: ["#eef3fb", "#e7edf8", "#dbe6f6"],
    glow: "rgba(70, 140, 230, 0.16)",
    cell: "54, 92, 168",
    cellAlpha: 0.2,
    cellFill: "54, 120, 210",
    star: "30, 52, 110",
    starWarm: "176, 116, 0",
    starAlpha: 0.5,
  },
};

/** Repeatable noise: the same cell always lands on the same value, so resizing never reshuffles the sky. */
function noise(x: number, y: number, salt: number): number {
  let h = Math.imul(x ^ 0x9e3779b9, 0x85ebca6b) ^ Math.imul(y + salt * 374761393, 0xc2b2ae35);
  h = Math.imul(h ^ (h >>> 15), 0x2545f491);
  return ((h ^ (h >>> 13)) >>> 0) / 4294967296;
}

/**
 * 0..1: how much of the star field shows at this point. A star right after a
 * word reads as a full stop, so the sky stays empty where pages put text on it:
 * left of the orbit map on a wide window, above and below it on a narrow one.
 */
function starlight(x: number, y: number, width: number, height: number): number {
  const ramp = (from: number, to: number, v: number): number => Math.min(1, Math.max(0, (v - from) / (to - from)));
  if (width >= 900) return ramp(0.37, 0.45, x / width);
  return ramp(64, 96, y) * ramp(0.47, 0.42, y / height);
}

function hexPath(ctx: CanvasRenderingContext2D, x: number, y: number, r: number): void {
  ctx.beginPath();
  for (let i = 0; i < 6; i += 1) {
    const a = (Math.PI / 3) * i;
    const px = x + r * Math.cos(a);
    const py = y + r * Math.sin(a);
    if (i === 0) ctx.moveTo(px, py);
    else ctx.lineTo(px, py);
  }
  ctx.closePath();
}

function draw(canvas: HTMLCanvasElement): void {
  const width = window.innerWidth;
  const height = window.innerHeight;
  const ctx = canvas.getContext("2d");
  if (!ctx || width < 1 || height < 1) return;
  const dpr = Math.min(window.devicePixelRatio || 1, 2);
  canvas.width = Math.round(width * dpr);
  canvas.height = Math.round(height * dpr);
  // Fixed size, anchored at the bottom in CSS: a phone keyboard sliding in crops the sky instead of squashing it.
  canvas.style.width = `${width}px`;
  canvas.style.height = `${height}px`;
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

  const ink = INKS[document.documentElement.dataset.theme === "light" ? "light" : "dark"];
  const sky = ctx.createLinearGradient(0, 0, 0, height);
  sky.addColorStop(0, ink.sky[0]);
  sky.addColorStop(0.55, ink.sky[1]);
  sky.addColorStop(1, ink.sky[2]);
  ctx.fillStyle = sky;
  ctx.fillRect(0, 0, width, height);

  // Cherenkov light rising from the lattice, the blue of a reactor pool.
  const pool = ctx.createRadialGradient(width / 2, height * 1.12, 0, width / 2, height * 1.12, Math.max(width * 0.62, height * 0.7));
  pool.addColorStop(0, ink.glow);
  pool.addColorStop(1, "rgba(0, 0, 0, 0)");
  ctx.fillStyle = pool;
  ctx.fillRect(0, 0, width, height);

  // Measured from the bottom edge, so the lattice stays anchored there.
  const reach = Math.max(300, height * 0.62);
  const cols = Math.ceil(width / (CELL * 1.5)) + 1;
  const rows = Math.ceil(height / (CELL * SQRT3)) + 1;
  ctx.lineWidth = 1;
  for (let col = 0; col <= cols; col += 1) {
    for (let row = 0; row <= rows; row += 1) {
      const up = (row + (col % 2 ? 0.5 : 0)) * CELL * SQRT3;
      const a = noise(col, row, 1);
      const b = noise(col, row, 2);
      const c = noise(col, row, 3);
      // 0 = still part of the lattice, 1 = a free star
      const free = Math.min(1, Math.max(0, up / reach + (a - 0.5) * 0.42));
      const drift = free * free * CELL * 1.7;
      const x = col * CELL * 1.5 + (b - 0.5) * drift;
      const y = height - up + (c - 0.5) * drift;
      const size = CELL * 0.93 * Math.pow(1 - free, 1.25);
      if (size > 2.6) {
        hexPath(ctx, x, y, size);
        if (b > 0.9) {
          ctx.fillStyle = `rgba(${ink.cellFill}, ${(0.05 + (b - 0.9) * 0.9) * (1 - free)})`;
          ctx.fill();
        }
        ctx.strokeStyle = `rgba(${ink.cell}, ${ink.cellAlpha * (0.45 + 0.55 * (1 - free))})`;
        ctx.stroke();
        continue;
      }
      // Few bright stars, many faint ones, as in a real sky.
      const mag = Math.pow(a * 0.5 + c * 0.5, 7);
      if (up > reach && b < 0.45) continue;
      if (noise(col, row, 4) >= starlight(x, y, width, height)) continue;
      const r = Math.min(1.6, 0.45 + mag * 9);
      const alpha = Math.min(1, 0.2 + mag * 5 + c * 0.22) * ink.starAlpha;
      const tone = b > 0.88 ? ink.starWarm : ink.star;
      // Light spills around a star; ink on paper does not.
      if (r > 1 && ink === INKS.dark) {
        const reachOut = r * 4;
        const halo = ctx.createRadialGradient(x, y, 0, x, y, reachOut);
        halo.addColorStop(0, `rgba(${tone}, ${alpha * 0.34})`);
        halo.addColorStop(1, `rgba(${tone}, 0)`);
        ctx.fillStyle = halo;
        ctx.fillRect(x - reachOut, y - reachOut, reachOut * 2, reachOut * 2);
      }
      ctx.fillStyle = `rgba(${tone}, ${alpha})`;
      ctx.beginPath();
      ctx.arc(x, y, r, 0, Math.PI * 2);
      ctx.fill();
    }
  }
}

export function initCosmos(): void {
  if (document.getElementById(CANVAS_ID)) return;
  const canvas = document.createElement("canvas");
  canvas.id = CANVAS_ID;
  canvas.setAttribute("aria-hidden", "true");
  document.body.prepend(canvas);

  let timer = 0;
  const redraw = (): void => {
    window.clearTimeout(timer);
    timer = window.setTimeout(() => draw(canvas), 90);
  };
  draw(canvas);
  window.addEventListener("resize", redraw);
  new MutationObserver(() => draw(canvas)).observe(document.documentElement, {
    attributes: true,
    attributeFilter: ["data-theme"],
  });
}
