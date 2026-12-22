#!/usr/bin/env node
// Optional end-to-end test in an isolated Playwright browser profile.
// Drive public controls and inspect the game's own checkpoints. No debug
// commands, simulated saves on disk or modifications to the server.
const assert = require("node:assert/strict");
const path = require("node:path");
const playwright = require(require.resolve("playwright", {
  paths: [path.resolve(__dirname, "../target/browser-check")],
}));

const args = process.argv.slice(2);
const url = args.find(arg => !arg.startsWith("--")) || "http://127.0.0.1:8000/";
const touch = args.includes("--touch");
const firefox = args.includes("--firefox");
const timeout = 45000;
const wait = (page, predicate) => page.waitForFunction(predicate, null, {timeout});
const key = "darkpole/campaign.json";
const read = (page, name = key) => page.evaluate(k => JSON.parse(localStorage.getItem(k)), name);
const ready = async page => {
  await wait(page, () => document.body.dataset.state === "ready");
  await page.waitForTimeout(400); // Let the loading artwork finish fading.
  assert.equal(await page.locator("canvas").count(), 1);
};

async function desktopTest(page) {
  const resume = async () => {
    await page.mouse.click(200, 367);
    await wait(page, () => document.pointerLockElement || !document.getElementById("grab").hidden);
    if (await page.isVisible("#grab")) await page.click("#resume");
    await wait(page, () => document.pointerLockElement);
  };
  await resume();
  const initial = await read(page);
  assert.ok(initial && initial.seconds === 0);
  await page.keyboard.down("w");
  await page.waitForTimeout(820);
  await page.keyboard.up("w");
  await page.mouse.move(645, 346);
  await page.mouse.move(676, 331, {steps: 5});
  await page.mouse.down();
  await page.waitForTimeout(240);
  await page.mouse.up();
  await page.keyboard.press("F5");
  await wait(page, () => !!localStorage.getItem("darkpole/campaign.bak"));
  const walked = await read(page);
  assert.notDeepEqual(walked.pos, initial.pos);
  assert.notEqual(walked.yaw, initial.yaw);
  assert.ok(walked.mag[0] < initial.mag[0]);
  await page.keyboard.press("m");
  await wait(page, () => !document.pointerLockElement);
  await page.keyboard.press("m");
  await wait(page, () => document.pointerLockElement);
  await page.waitForTimeout(300);
  await page.keyboard.press("Escape");
  await wait(page, () => !document.pointerLockElement);
  const saved = await read(page);
  assert.ok(saved.seconds > walked.seconds);
  await page.reload();
  await ready(page);
  assert.deepEqual(await read(page), saved);
  assert.deepEqual(await read(page, "darkpole/campaign.bak"), walked);

  // Damage only the fresh profile's primary save. Continue must recover
  // the previous valid checkpoint and leave its backup intact.
  await page.evaluate(k => localStorage.setItem(k, "{"), key);
  await page.reload();
  await ready(page);
  await resume();
  await page.keyboard.press("F5");
  await wait(page, () => localStorage.getItem("darkpole/campaign.json") !== "{");
  const restored = await read(page);
  assert.deepEqual(restored.mag, walked.mag);
  assert.deepEqual(restored.pos, walked.pos);
  assert.deepEqual(await read(page, "darkpole/campaign.bak"), walked);
}

async function touchTest(page) {
  const screen = name => page.waitForSelector('#pad[data-screen="' + name + '"]', {state: "attached"});
  const pad = name => page.locator('[data-pad="' + name + '"]');
  await page.touchscreen.tap(195, 198);
  await screen("Play");
  const initial = await read(page);
  const bounds = await pad("fire").boundingBox();
  const x = bounds.x + bounds.width / 2, y = bounds.y + bounds.height / 2;
  const session = await page.context().newCDPSession(page);
  function fingers(type, points) {
    const touchPoints = points.map(([x, y, id]) => ({x, y, id, radiusX: 4, radiusY: 4}));
    return session.send("Input.dispatchTouchEvent", {type, touchPoints});
  }
  await fingers("touchStart", [[62, 229, 1]]);
  await fingers("touchMove", [[62, 176, 1]]);
  await fingers("touchStart", [[62, 176, 1], [x, y, 2]]);
  await fingers("touchMove", [[62, 176, 1], [x + 24, y - 19, 2]]);
  await page.waitForTimeout(650);
  await fingers("touchEnd", []);
  await pad("map").tap();
  await screen("Map");
  await pad("plus").tap();
  await page.touchscreen.tap(140, 374);
  await screen("Play");
  await page.setViewportSize({width: 390, height: 844});
  await page.waitForSelector("#rotate");
  await page.waitForTimeout(350);
  await page.setViewportSize({width: 844, height: 390});
  await screen("Pause");
  const paused = await read(page);
  assert.ok(paused.mag[0] < initial.mag[0]);
  assert.notEqual(paused.yaw, initial.yaw);
  assert.notDeepEqual(paused.pos, initial.pos);
}

async function main() {
  if (firefox && touch) throw new Error("The two-finger check requires Chromium's DevTools protocol.");
  const engine = firefox ? playwright.firefox : playwright.chromium;
  const browser = await engine.launch({
    headless: !args.includes("--headed"),
    executablePath: process.env.BROWSER_EXE || undefined,
  });
  const errors = [];
  try {
    const page = await browser.newPage(touch
      ? {viewport: {width: 844, height: 390}, deviceScaleFactor: 2, hasTouch: true, isMobile: true}
      : {viewport: {width: 1280, height: 720}});
    page.on("pageerror", error => errors.push(error.message));
    await page.goto(url, {timeout});
    await ready(page);
    const renderer = await page.locator("canvas").getAttribute("data-renderer");
    assert.ok(["webgpu", "webgl"].includes(renderer));
    await (touch ? touchTest(page) : desktopTest(page));
    assert.deepEqual(errors, []);
    console.log("Passed", engine.name(), renderer, touch ? "multitouch" : "desktop and backup recovery", url);
  } finally {
    await browser.close();
  }
}
main().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
