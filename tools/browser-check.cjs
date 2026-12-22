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
const shop = args.includes("--shop");
const beacon = args.includes("--beacon");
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

async function resume(page) {
  await page.bringToFront();
  await page.mouse.click(200, 367);
  await wait(page, () => document.pointerLockElement || !document.getElementById("grab").hidden);
  if (await page.isVisible("#grab")) await page.click("#resume");
  await wait(page, () => document.pointerLockElement);
}

async function desktopTest(page) {
  await resume(page);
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
  await resume(page);
  await page.keyboard.press("F5");
  await wait(page, () => localStorage.getItem("darkpole/campaign.json") !== "{");
  const restored = await read(page);
  assert.deepEqual(restored.mag, walked.mag);
  assert.deepEqual(restored.pos, walked.pos);
  assert.deepEqual(await read(page, "darkpole/campaign.bak"), walked);
}

// Walk to the first cache and trade the proceeds at Ivar's stall. F5
// checkpoints let the driver correct for different rendering speeds.
async function shopTest(page) {
  const pad = action => page.locator('[data-pad="' + action + '"]');
  const screen = name => page.waitForSelector('#pad[data-screen="' + name + '"]', {state: "attached"});
  const interact = () => touch ? pad("use").tap() : page.keyboard.press("e");
  const tap = (x, y) => page.touchscreen.tap(422 + (x - 800) * 390 / 900, y * 390 / 900);
  if (touch) {
    await page.touchscreen.tap(195, 198);
    await screen("Play");
  } else {
    await resume(page);
  }
  const initial = await read(page);
  assert.equal(initial.scrap, 30);
  assert.equal(initial.armour.worn, "Watch");
  async function walk(axis, goal, tolerance) {
    let run = await read(page);
    for (let i = 0; i < 10; ++i) {
      const step = goal - run.pos[axis];
      if (Math.abs(step) < tolerance) return;
      const button = axis === 0 ? step < 0 ? "a" : "d" : step < 0 ? "w" : "s";
      await page.keyboard.down(button);
      await page.waitForTimeout(Math.max(55, 1000 * Math.abs(step) / 5.62));
      await page.keyboard.up(button);
      await page.waitForTimeout(320);
      await page.keyboard.press("F5");
      await page.waitForFunction(seconds =>
        JSON.parse(localStorage.getItem("darkpole/campaign.json")).seconds > seconds, run.seconds, {timeout});
      run = await read(page);
    }
    assert.fail("Missed approach to the counter at " + run.pos);
  }
  await walk(0, 5.04, 0.32);
  await walk(2, 2168.9, 0.43);
  await interact();
  await wait(page, () => JSON.parse(localStorage.getItem("darkpole/campaign.json")).scrap === 90);
  await walk(2, 2171.8, 0.42);
  await interact();
  if (touch) {
    await screen("Trade(0)");
    await tap(850, 756); // slot three
    await page.waitForTimeout(250);
    await tap(1300, 749); // Icicle
    await wait(page, () => JSON.parse(localStorage.getItem("darkpole/campaign.json")).ranks[4] === 1);
    const sale = await read(page);
    assert.equal(sale.slots[2], 4);
    assert.equal(sale.scrap, 5);
    await tap(910, 76); // armour
    await page.waitForTimeout(250);
    await tap(1300, 749); // insufficient funds
    await page.waitForTimeout(250);
    await tap(170, 861);
    await screen("Play");
    await pad("pause").tap();
    await screen("Pause");
    assert.deepEqual((await read(page)).armour, initial.armour);
    assert.equal((await read(page)).scrap, 5);
  } else {
    await wait(page, () => !document.pointerLockElement);
    await page.keyboard.press("Tab");
    await page.waitForTimeout(250);
    await page.mouse.click(176, 351); // preview Ash veil
    await page.waitForTimeout(210);
    assert.equal((await read(page)).scrap, 90);
    await page.keyboard.press("w");
    await page.waitForTimeout(210);
    await page.keyboard.press("e");
    await wait(page, () => JSON.parse(localStorage.getItem("darkpole/campaign.json")).armour.worn === "Courier");
    assert.equal((await read(page)).scrap, 10);
    await page.keyboard.press("Escape");
    await wait(page, () => document.pointerLockElement || !document.getElementById("grab").hidden);
    if (await page.isVisible("#grab")) await page.click("#resume");
    await wait(page, () => document.pointerLockElement);
    await page.keyboard.press("i");
    await wait(page, () => !document.pointerLockElement);
    for (const key of ["r", "w", "e", "s", "e"]) {
      await page.keyboard.press(key);
      await page.waitForTimeout(220);
      if (key === "e") assert.equal((await read(page)).scrap, 10);
    }
    assert.equal((await read(page)).armour.worn, "Courier");
  }
  const saved = await read(page);
  await page.reload();
  await ready(page);
  for (const field of ["armour", "scrap", "ranks", "slots"]) {
    assert.deepEqual((await read(page))[field], saved[field]);
  }
}

// Follow a complete rotation in real gameplay time, including an attempted
// duplicate call, checkpoint restoration and the two-minute cooldown.
async function beaconTest(page) {
  await resume(page);
  const initial = await read(page);
  await page.keyboard.press("l");
  await page.mouse.down();
  await page.mouse.up();
  await page.waitForTimeout(280);
  assert.equal((await read(page)).squad, null, "Cannot mark the skyline");
  // Playwright's Firefox sends every locked move relative to the viewport
  // centre. Chromium sends the displacement from the title-screen click.
  // Send one downward movement to mark the road ten metres ahead.
  const {width, height} = page.viewportSize();
  const [x, y] = firefox ? [width / 2, height / 2] : [200, 367];
  await page.mouse.move(x, y + 109);
  await page.mouse.down();
  await wait(page, () => !!JSON.parse(localStorage.getItem("darkpole/campaign.json")).squad);
  await page.waitForTimeout(550);
  await page.mouse.up();
  const dispatch = await read(page);
  assert.equal(dispatch.squad.guards.length, 3);
  assert.ok(Math.abs(dispatch.squad.landing.mark[1] - initial.pos[2] + 10) < 2);
  await page.keyboard.press("l");
  await wait(page, () => JSON.parse(localStorage.getItem("darkpole/campaign.json")).squad?.elapsed >= 4.75);
  await page.reload();
  await ready(page);
  await resume(page);
  const restored = await read(page);
  assert.deepEqual(restored.squad.landing, dispatch.squad.landing);
  assert.deepEqual(restored.mag, initial.mag);
  await page.waitForFunction(() => JSON.parse(localStorage.getItem("darkpole/campaign.json")).beacon_cooldown > 0,
    null, {timeout: 150000});
  await page.keyboard.press("l");
  await page.waitForTimeout(220);
  await page.keyboard.press("F5");
  await page.waitForTimeout(340);
  const cooling = await read(page);
  assert.equal(cooling.squad, null);
  assert.ok(cooling.beacon_cooldown > 115 && cooling.beacon_cooldown <= 120);
  await page.reload();
  await ready(page);
  await resume(page);
  const resupply = await read(page);
  assert.ok(resupply.beacon_cooldown > 110 && resupply.beacon_cooldown <= cooling.beacon_cooldown);
  assert.equal(resupply.squad, null);
  await page.waitForFunction(() => JSON.parse(localStorage.getItem("darkpole/campaign.json")).beacon_cooldown === 0,
    null, {timeout: 360000});
  await page.keyboard.press("l");
  await page.mouse.down();
  await page.mouse.up();
  await wait(page, () => !!JSON.parse(localStorage.getItem("darkpole/campaign.json")).squad);
  assert.deepEqual((await read(page)).mag, initial.mag);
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
  // Open, cancel and open again. Hiding the pack must release the button.
  for (let i = 0; i < 3; i++) {
    await pad("pack").tap();
    await pad("beacon").tap();
    await page.waitForTimeout(120);
  }
  await fingers("touchStart", [[433, 148, 1]]);
  await fingers("touchMove", [[433, 181, 1]]);
  await fingers("touchEnd", []);
  await pad("fire").tap();
  await wait(page, () => !!JSON.parse(localStorage.getItem("darkpole/campaign.json")).squad);
  const call = await read(page);
  assert.equal(call.squad.guards.length, 3);
  assert.deepEqual(call.mag, initial.mag);
  await page.waitForTimeout(430);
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
  if (beacon && touch) throw new Error("The full cooldown test uses desktop controls.");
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
    const test = shop ? shopTest : touch ? touchTest : beacon ? beaconTest : desktopTest;
    await test(page);
    assert.deepEqual(errors, []);
    console.log("Passed", engine.name(), renderer, test.name, url);
  } finally {
    await browser.close();
  }
}
main().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
