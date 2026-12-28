// The programs of a made-up home or cloud: on this computer only, in a folder that goes away after.
import { execFileSync, spawn } from "node:child_process";
import { mkdtempSync, openSync, rmSync } from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";

export const folder = mkdtempSync(join(process.env.E2E_DIR ?? tmpdir(), "homecam-e2e-"));
const running = new Map();

export function freePort() {
  return new Promise((done) => {
    const server = createServer().listen(0, "127.0.0.1", () => {
      const { port } = server.address();
      server.close(() => done(port));
    });
  });
}

// One command to its end; its words back.
export function run(program, args, env, input) {
  return execFileSync(program, args, { env: { ...process.env, ...env }, input, encoding: "utf8" });
}

// A program that stays; its words go to <name>.log.
export function start(name, program, args, env) {
  const log = openSync(join(folder, `${name}.log`), "a");
  const child = spawn(program, args, { env: { ...process.env, ...env }, stdio: ["ignore", log, log] });
  child.on("error", (error) => console.log(`  ${name}: ${error.message}`));
  running.set(name, child);
}

export async function stop(name) {
  const child = running.get(name);
  running.delete(name);
  if (!child || child.exitCode !== null) return;
  const gone = new Promise((done) => {
    child.once("exit", done);
  });
  child.kill("SIGTERM");
  await gone;
}

// Everything stops, and the folder goes unless something is to be looked at.
export async function stopAll() {
  for (const name of [...running.keys()].reverse()) await stop(name);
  if (process.exitCode) console.log(`the programs' words and data: ${folder}`);
  else rmSync(folder, { recursive: true, force: true });
}
