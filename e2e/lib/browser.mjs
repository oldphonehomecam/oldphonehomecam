// A browser as a person has it: a phone's size, English, and taps on the words that they read.
import puppeteer from "puppeteer-core";
import { until } from "./checks.mjs";

const CHROME = process.env.CHROME ?? "/usr/bin/google-chrome-stable";

export function browser() {
  const args = ["--no-sandbox", "--autoplay-policy=no-user-gesture-required", "--lang=en-GB"];
  return puppeteer.launch({ executablePath: CHROME, headless: true, args });
}

// A page of its own, with no login from another one. `errors` collects what broke in it.
export async function page(browser) {
  const context = await browser.createBrowserContext();
  const page = await context.newPage();
  await page.setViewport({ width: 393, height: 850, deviceScaleFactor: 2, hasTouch: true, isMobile: true });
  page.errors = [];
  page.on("pageerror", (error) => page.errors.push(error.message));
  page.on("console", (line) => {
    if (/disposed|panick/.test(line.text())) page.errors.push(line.text());
  });
  return page;
}

export const words = (page, where = "body") =>
  page.$eval(where, (e) => e.innerText.replace(/\s+/g, " ").trim()).catch(() => "");

export const says = (page, wanted, seconds) => until(async () => wanted.test(await words(page)), seconds);

// Taps the button or link in sight that says this, or starts with it.
export async function tap(page, wanted) {
  const tapped = await until(() => page.evaluate(tapWords, wanted));
  if (!tapped) throw new Error(`nothing to tap says "${wanted}" on ${page.url()}: ${await words(page)}`);
}

function tapWords(wanted) {
  const top = [...document.querySelectorAll("dialog[open], .modal")].at(-1) ?? document.body;
  const seen = (e) => e.checkVisibility({ visibilityProperty: true }) && e.getBoundingClientRect().width > 0;
  const all = [...top.querySelectorAll("button, a, summary, [role=button]")].filter((e) => seen(e) && !e.disabled);
  const says = (e) => [e.innerText.replace(/\s+/g, " ").trim(), e.getAttribute("aria-label") ?? ""];
  const found = all.find((e) => says(e).includes(wanted)) ?? all.find((e) => says(e).some((w) => w.startsWith(wanted)));
  found?.click();
  return Boolean(found);
}

export async function type(page, field, text) {
  await page.waitForSelector(field, { visible: true });
  await page.click(field, { count: 3 });
  await page.type(field, text);
}

// What an address of the page's own server answers.
export const ask = (page, path, method = "GET") =>
  page.evaluate(
    async (path, method) => {
      const answer = await fetch(path, { method });
      const text = await answer.text();
      return { status: answer.status, json: text.startsWith("{") || text.startsWith("[") ? JSON.parse(text) : null };
    },
    path,
    method,
  );
