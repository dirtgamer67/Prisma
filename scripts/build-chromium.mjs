// Baut die Fassung der YT-Music-Brücke für Chrome, Edge, Opera und Brave nach extension/dist/chromium.
// Gleicher Code wie die Firefox-Erweiterung (extension/firefox), dazu aus extension/chromium:
// Manifest V3 (fester Schlüssel → immer dieselbe Erweiterungs-ID, die bridge.rs zulässt) und pageWorld.js.
import { copyFileSync, mkdirSync, readdirSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const shared = join(root, "extension", "firefox");
const own = join(root, "extension", "chromium");
const out = join(root, "extension", "dist", "chromium");

rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
for (const name of readdirSync(shared).filter((n) => n.endsWith(".js"))) copyFileSync(join(shared, name), join(out, name));
for (const name of readdirSync(own)) copyFileSync(join(own, name), join(out, name));
copyFileSync(join(root, "src-tauri", "icons", "128x128.png"), join(out, "icon.png"));
console.log(`Chromium-Erweiterung gebaut: ${out}`);
