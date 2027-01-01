// Materializes every AI Coordinator binary asset (app icons for Android
// mipmap / Windows ico / macOS icns / iOS / Store logos, public logo,
// extension icons, provider logos, notification sounds) from the base64
// manifest in ai-coordinator-icons.json. Binary files cannot be pushed
// through the text-only GitHub connector, so the build regenerates them
// here before bundling. Regenerate the manifest itself with
// scripts/generate-nuclear-icons.py (new reactor-core icon set).
import { readFileSync, writeFileSync, mkdirSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const manifest = JSON.parse(
  readFileSync(join(root, "scripts/ai-coordinator-icons.json"), "utf8"),
);
let written = 0;
for (const [rel, b64] of Object.entries(manifest)) {
  const dest = join(root, rel);
  const buf = Buffer.from(b64, "base64");
  if (existsSync(dest) && readFileSync(dest).equals(buf)) continue;
  mkdirSync(dirname(dest), { recursive: true });
  writeFileSync(dest, buf);
  written++;
}
console.log(
  `ai-coordinator icons: ${written} written, ${Object.keys(manifest).length} total`,
);
