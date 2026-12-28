// Saying what is right and what isn't, and waiting for what takes a moment.

let failed = 0;

export function check(right, what) {
  console.log(right ? "  ok  " : "  FAIL", what);
  if (!right) failed++;
}

// Until `look` gives something, or the time is up: then its last answer.
export async function until(look, seconds = 20) {
  const end = Date.now() + seconds * 1000;
  for (;;) {
    const found = await look();
    if (found || Date.now() > end) return found;
    await new Promise((done) => setTimeout(done, 250));
  }
}

// The step is right as soon as `look` gives something.
export async function checkSoon(look, what, seconds) {
  const found = await until(look, seconds);
  check(found, what);
  return found;
}

export function finish() {
  console.log(failed ? `${failed} FAILED` : "all right");
  process.exitCode = failed ? 1 : 0;
}
