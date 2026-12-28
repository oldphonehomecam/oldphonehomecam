// The smallest files that pass for a built web app: node no-web.mjs <folder>
import { mkdirSync, writeFileSync } from "node:fs";
import { brotliCompressSync } from "node:zlib";

const folder = process.argv[2];
const files = {
  "index.html": "<!doctype html>",
  "style.css": "",
  "app.js": "",
  "app_bg.wasm": "\0asm",
  "manifest.webmanifest": "{}",
  "icons/icon.svg": "<svg/>",
};
mkdirSync(`${folder}/icons`, { recursive: true });
for (const [name, text] of Object.entries(files)) writeFileSync(`${folder}/${name}.br`, brotliCompressSync(text));
for (const size of [180, 192, 512]) writeFileSync(`${folder}/icons/icon-${size}.png`, "");
