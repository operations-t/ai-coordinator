/**
 * Turns the accent colour someone picked into one that stays readable.
 *
 * The same accent is used for text, outlines and filled buttons in both themes.
 * A pale blue is readable on space and unreadable on paper, so it is lightened
 * or darkened until it passes WCAG AA (4.5:1), and the text on top of a filled
 * button is whichever of near-black or white reads better.
 */

type Rgb = [number, number, number];

const WHITE: Rgb = [255, 255, 255];
const INK: Rgb = [4, 16, 32];

/** The least favourable surface accent text lands on: a little beyond --fx-hull-3 (dark) and --fx-void (light) in fusion.css. */
const GROUND: Record<"dark" | "light", Rgb> = { dark: [32, 46, 82], light: [216, 226, 243] };

function parseHex(hex: string): Rgb {
  const n = parseInt(hex.replace("#", ""), 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

function toHex(rgb: Rgb): string {
  return `#${rgb.map((v) => Math.round(v).toString(16).padStart(2, "0")).join("")}`;
}

function mix(a: Rgb, b: Rgb, share: number): Rgb {
  return [0, 1, 2].map((i) => a[i] + (b[i] - a[i]) * share) as Rgb;
}

/** Same hue, other lightness (0..1). Mixing with black or white instead would turn the colour muddy. */
function withLightness([r, g, b]: Rgb, lightness: number): Rgb {
  const max = Math.max(r, g, b) / 255;
  const min = Math.min(r, g, b) / 255;
  const l = (max + min) / 2;
  const chroma = max - min;
  const sat = chroma === 0 ? 0 : chroma / (1 - Math.abs(2 * l - 1));
  const newChroma = sat * (1 - Math.abs(2 * lightness - 1));
  return [r, g, b].map((v) => {
    const position = chroma === 0 ? 0.5 : (v / 255 - min) / chroma;
    return (lightness - newChroma / 2 + position * newChroma) * 255;
  }) as Rgb;
}

function lightnessOf(rgb: Rgb): number {
  return (Math.max(...rgb) + Math.min(...rgb)) / 510;
}

function luminance(rgb: Rgb): number {
  const [r, g, b] = rgb.map((v) => {
    const c = v / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

export function contrast(a: Rgb, b: Rgb): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

export interface AccentTokens {
  primary: string;
  hover: string;
  soft: string;
  onPrimary: string;
}

export function accentTokens(hex: string, theme: "dark" | "light"): AccentTokens {
  const step = theme === "dark" ? 0.01 : -0.01;
  let accent = parseHex(hex);
  for (let l = lightnessOf(accent); l >= 0 && l <= 1 && contrast(accent, GROUND[theme]) < 4.6; l += step) {
    accent = withLightness(parseHex(hex), l);
  }
  const ink = contrast(accent, INK) >= contrast(accent, WHITE) ? INK : WHITE;
  const [r, g, b] = accent.map(Math.round);
  return {
    primary: toHex(accent),
    // Hover moves away from the button's text, so the label never loses contrast.
    hover: toHex(mix(accent, ink === INK ? WHITE : INK, 0.16)),
    soft: `rgba(${r}, ${g}, ${b}, 0.14)`,
    onPrimary: toHex(ink),
  };
}
