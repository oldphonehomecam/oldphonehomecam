// A home from nothing: its computer, a camera that asks to join, its first video, and a restart.
import { join } from "node:path";
import { browser, page, says, tap, type, words } from "./lib/browser.mjs";
import { check, checkSoon, finish, until } from "./lib/checks.mjs";
import { folder, freePort, run, start, stop, stopAll } from "./lib/programs.mjs";

const { HOMECAMD, WEB_DIR } = process.env;
// a still room, which something crosses for eight seconds in every forty
const ROOM =
  "smptebars=size=1280x720:rate=15[room];color=white:size=240x400:rate=15[who];" +
  "[room][who]overlay=y=250:x='mod(t*130,1000)':enable='between(mod(t,40),12,20)'";
const PASSWORD = "only-for-this-try";
const port = await freePort();
const address = `http://127.0.0.1:${port}`;
const home = {
  STORE_DIR: join(folder, "computer"),
  HOME_ID: `e2e-${process.pid}`,
  HTTP_ADDR: `127.0.0.1:${port}`,
  HTTPS_ADDR: `127.0.0.1:${await freePort()}`,
  NAMES_SERVER: "",
  WEB_DIR,
};
const camera = {
  COMPUTER_URL: address,
  CAMERA_NAME: "Front door",
  CAMERA_DIR: join(folder, "camera"),
  SIZE: "1280x720",
  INPUT_ARGS: `-re -f lavfi -i ${ROOM}`,
  SPEAKER: "off",
  ENCODER: "software",
};
const startComputer = () => start("computer", HOMECAMD, ["computer"], home);
const answers = () =>
  until(() =>
    fetch(`${address}/api/status`).then(
      (a) => a.ok,
      () => false,
    ),
  );
const videos = (page) => page.$$eval("button.vid", (all) => all.length);
const playsPast = (page, seconds) =>
  page.$$eval("video", (all, seconds) => all.some((v) => v.currentTime > seconds && v.videoWidth > 0), seconds);

const chrome = await browser();
try {
  console.log("1. the home computer");
  run(HOMECAMD, ["computer", "name", "Seaside"], home);
  run(HOMECAMD, ["computer", "password"], home, `${PASSWORD}\n`);
  startComputer();
  check(await answers(), "it answers");
  const phone = await page(chrome);
  await phone.goto(`${address}/watch`);
  await phone.waitForSelector("#owner-btn, #owner-pw");
  if (await phone.$("#owner-btn")) await phone.click("#owner-btn");
  await type(phone, "#owner-pw", PASSWORD);
  await phone.click("#owner-go");
  await checkSoon(async () => !(await phone.$("#owner-pw, #owner-btn")), "the owner logs in");

  console.log("2. a camera asks to join");
  start("camera", HOMECAMD, ["camera"], camera);
  check(await says(phone, /Front door wants to join/, 40), "the owner sees who asks");
  await tap(phone, "Add it");
  check(await says(phone, /Front door added/), "it is added");

  console.log("3. what it films");
  await phone.click("button.tile");
  await checkSoon(() => playsPast(phone, 1), "live video plays", 30);
  await phone.goto(`${address}/watch`);
  await checkSoon(() => videos(phone), "what crossed the room is in the day", 90);
  await phone.click("button.vid");
  await checkSoon(() => playsPast(phone, 1), "the video plays", 30);

  console.log("4. the computer starts again");
  await stop("computer");
  startComputer();
  check(await answers(), "it answers again");
  await phone.goto(`${address}/watch`);
  await checkSoon(() => videos(phone), "the video is still there, and the login too");
  check(!/wants to join/.test(await words(phone)), "the camera is still in the home");
  await phone.click("button.tile");
  await checkSoon(() => playsPast(phone, 1), "live video plays again", 40);
  check(!phone.errors.length, `no page broke ${phone.errors.join("; ")}`);
} catch (error) {
  check(false, error.message);
}
finish();
await chrome.close();
await stopAll();
