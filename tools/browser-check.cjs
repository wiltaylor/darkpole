#!/usr/bin/env node
// Optional end-to-end test in an isolated Playwright browser profile.
// Drive public controls and inspect checkpoints. --intro plays a new
// campaign. Focused tests can import a save into this browser profile.
const assert = require("node:assert/strict");
const path = require("node:path");
const playwright = require(require.resolve("playwright", {
  paths: [path.resolve(__dirname, "../target/browser-check")],
}));

const args = process.argv.slice(2);
const url = args.find(arg => !arg.startsWith("--")) || "http://127.0.0.1:8000/";
const touch = args.includes("--touch");
const shop = args.includes("--shop");
const quests = args.includes("--quests");
const classes = args.includes("--classes");
const levels = args.includes("--levels");
const vehicles = args.includes("--vehicles");
const network = args.includes("--network");
const intro = args.includes("--intro");
const weapons = args.includes("--weapons");
const beacon = args.includes("--beacon");
const firefox = args.includes("--firefox");
const timeout = 45000;
const wait = (page, predicate) => page.waitForFunction(predicate, null, {timeout});
const key = "darkpole/campaign.json";
// Old checkpoints pre-filled every magazine. Migration clears unowned stock.
const ownedMag = run => run.mag.map((n, i) => run.ranks[i] ? n : 0);
const read = (page, name = key) => page.evaluate(k => JSON.parse(localStorage.getItem(k)), name);
const ready = async page => {
  await wait(page, () => document.body.dataset.state === "ready");
  await page.waitForTimeout(400); // Let the loading artwork finish fading.
  assert.equal(await page.locator("canvas").count(), 1);
};

const onScreen = (page, name) => page.waitForSelector('canvas[data-screen="' + name + '"]', {timeout});
const menuClick = (page, x, y) =>
  touch
    ? page.touchscreen.tap(422 + ((x - 800) * 390) / 900, (y * 390) / 900)
    : page.mouse.click(x * 0.8, y * 0.8);

async function inWorld(page) {
  await onScreen(page, "Play");
  if (touch) return;
  await wait(page, () => document.pointerLockElement || !document.getElementById("grab").hidden);
  if (await page.isVisible("#grab")) await page.click("#resume");
  await wait(page, () => document.pointerLockElement);
}

// Preserve coverage of pre-convoy campaigns and the controls at the old
// spawn. Import only into this isolated page. The intro test starts from
// a clean slot and never edits localStorage.
async function oldHearth(page) {
  const saved = await read(page);
  assert.equal(saved.opening, "Truck");
  delete saved.opening;
  delete saved.gun_levels;
  delete saved.drops;
  saved.version = 1;
  saved.slots = [0, 1, 2, 3];
  saved.ranks.fill(1, 0, 4);
  saved.mag = [30, 12, 7, 1, 40, 6, 5, 12, 100, 1, 7, 32, 9, 17];
  saved.spare = [180, 96, 56, 36, 240, 66, 45, 84, 400, 15, 63, 192, 72, 119];
  Object.assign(saved, {pos: [0, 70, 2177], seconds: 0, yaw: 0, pitch: 0.055});
  saved.visited[0] = true;
  await page.addInitScript(([key, run]) => {
    if (sessionStorage.getItem("hearth")) return;
    sessionStorage.setItem("hearth", "1");
    localStorage.setItem(key, JSON.stringify(run));
    localStorage.removeItem("darkpole/campaign.bak");
  }, [key, saved]);
  await page.reload();
  await ready(page);
  return resume(page);
}

async function resume(page) {
  await page.bringToFront();
  await onScreen(page, "Title");
  let start = [250, 459];
  let fresh = false;
  await menuClick(page, ...start);
  await page.waitForSelector('canvas:is([data-screen="Classes"],[data-screen="Play"])', {timeout});
  if ((await page.locator("canvas").getAttribute("data-screen")) === "Classes") {
    fresh = true;
    await menuClick(page, intro ? 1270 : 312, 386);
    await page.waitForTimeout(300);
    assert.equal(await read(page), null);
    start = [800, 755];
    await menuClick(page, ...start);
  }
  await inWorld(page);
  if (fresh && !intro && !network && !quests && !levels && !weapons) return oldHearth(page);
  return start.map(n => n * 0.8);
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
  assert.equal(walked.version, 2);
  assert.deepEqual(walked.gun_levels, initial.ranks);
  assert.deepEqual(walked.slots, initial.slots);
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
  await resume(page);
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
  const start = await resume(page);
  const initial = await read(page);
  await page.keyboard.press("l");
  await page.mouse.down();
  await page.mouse.up();
  await page.waitForTimeout(280);
  assert.equal((await read(page)).squad, null, "Cannot mark the skyline");
  // Playwright's Firefox sends every locked move relative to the viewport
  // centre. Chromium sends the displacement from the final menu click.
  // Send one downward movement to mark the road ten metres ahead.
  const {width, height} = page.viewportSize();
  const [x, y] = firefox ? [width / 2, height / 2] : start;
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
  assert.deepEqual(restored.mag, ownedMag(initial));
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
  assert.deepEqual((await read(page)).mag, ownedMag(initial));
}

async function touchTest(page) {
  const screen = name => page.waitForSelector('#pad[data-screen="' + name + '"]', {state: "attached"});
  const pad = name => page.locator('[data-pad="' + name + '"]');
  await resume(page);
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
  assert.deepEqual(call.mag, ownedMag(initial));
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

// Walk out of the fortress and back with the starter. The armed models
// use a staged high-level hunter in this isolated browser profile.
async function vehicleTest(page) {
  const pad = action => page.locator('[data-pad="' + action + '"]');
  const use = () => (touch ? pad("use").tap() : page.keyboard.press("e"));
  const menu = async (k, x, y) => {
    if (touch) await menuClick(page, x, y);
    else await page.keyboard.press(k);
    await page.waitForTimeout(190);
  };
  const checkpoint = async () => {
    const old = await read(page);
    await page.keyboard.press("F5");
    await page.waitForFunction(
      t => JSON.parse(localStorage.getItem("darkpole/campaign.json")).seconds > t,
      old.seconds,
      {timeout},
    );
    return read(page);
  };
  const reload = async () => {
    await page.reload();
    await ready(page);
    await resume(page);
    await page.waitForTimeout(250);
  };
  async function walk(axis, goal) {
    let run = await checkpoint();
    for (let i = 0; i < 9; ++i) {
      const d = goal - run.pos[axis];
      if (Math.abs(d) < 0.53) return;
      const k = axis === 0 ? (d > 0 ? "d" : "a") : d > 0 ? "s" : "w";
      await page.keyboard.down(k);
      await page.waitForTimeout(Math.max(60, (Math.abs(d) * 1000) / 5.62));
      await page.keyboard.up(k);
      await page.waitForTimeout(330);
      run = await checkpoint();
    }
    assert.fail("Missed " + goal + " at " + run.pos);
  }
  await resume(page);
  const initial = await read(page);
  assert.equal(initial.cold_start, "Available");
  assert.equal(await pad("sled").count(), 0);
  await page.keyboard.press("v");
  await page.waitForTimeout(300);
  assert.deepEqual((await checkpoint()).snowmobiles, Array(13).fill("InTown"));
  await walk(2, 2160.5);
  await use();
  await onScreen(page, "Machinist");
  await menu("Escape", 1357, 789);
  await inWorld(page);
  assert.equal((await checkpoint()).cold_start, "Available");
  await use();
  await onScreen(page, "Machinist");
  await menu("Enter", 973, 789);
  await inWorld(page);
  const accepted = await checkpoint();
  assert.equal(accepted.cold_start, "Searching");
  assert.equal(accepted.waypoint, "ColdStart");
  await walk(0, -1.7);
  await walk(2, 2080.6);
  await use();
  await page.waitForTimeout(250);
  assert.equal((await checkpoint()).cold_start, "Recovered");
  await reload();
  assert.equal((await checkpoint()).cold_start, "Recovered");
  await walk(2, 2160.6);
  await use();
  await onScreen(page, "Machinist");
  await menu("Enter", 973, 789);
  await inWorld(page);
  const paid = await checkpoint();
  assert.equal(paid.cold_start, "Complete");
  assert.equal(paid.scrap, initial.scrap + 25);
  assert.equal(paid.xp, initial.xp + 65);
  console.log("Cold Start completed", paid.scrap, "scrap", paid.xp, "XP");
  await walk(2, 2164.1);
  await walk(0, 3.4);
  await use();
  await onScreen(page, "Hire(0)");
  await menu("4", 267, 613);
  await menu("Enter", 1262, 782);
  await onScreen(page, "Hire(0)");
  assert.equal((await read(page)).scrap, paid.scrap);
  await menu("Escape", 145, 861);
  await inWorld(page);
  const eligible = await checkpoint();
  assert.equal(eligible.scrap, paid.scrap);
  await use();
  await onScreen(page, "Hire(0)");
  await menu("Enter", 1262, 782);
  await inWorld(page);
  await page.keyboard.press("v");
  await page.waitForTimeout(220);
  const hired = await checkpoint();
  assert.equal(hired.scrap, paid.scrap - 25);
  assert.equal(hired.fleet[0].tier, "Rook");
  assert.equal(hired.fleet[0].hp, 100);
  assert.equal(hired.snowmobiles[0], "Riding");
  if (touch) {
    assert.equal(await pad("fire").isVisible(), false);
    assert.equal(await pad("use").textContent(), "Park");
    assert.equal(await pad("reload").textContent(), "Pool");
    await pad("crouch").tap();
    assert.equal(await pad("crouch").getAttribute("class"), "on");
  }
  await use();
  await page.waitForTimeout(240);
  assert.ok((await checkpoint()).snowmobiles[0].Parked);
  if (touch) {
    assert.equal(await pad("fire").isVisible(), true);
    assert.equal(await pad("use").textContent(), "Use");
    assert.equal(await pad("crouch").evaluate(e => e.classList.contains("on")), false);
  }
  await reload();
  await use();
  await page.waitForTimeout(240);
  const remounted = await checkpoint();
  assert.equal(remounted.snowmobiles[0], "Riding");
  assert.equal(remounted.scrap, hired.scrap);
  const exchange = () => (touch ? pad("reload").tap() : page.keyboard.press("r"));
  await exchange();
  await onScreen(page, "Hire(0)");
  await menu("Enter", 1262, 782);
  await onScreen(page, "Hire(0)");
  await menu("Escape", 145, 861);
  await inWorld(page);
  assert.equal((await checkpoint()).scrap, hired.scrap);
  for (const [i, tier, hull, price] of [
    [2, "Harrier", 235, 105],
    [3, "Reaver", 330, 170],
  ]) {
    const hunter = {...(i === 2 ? eligible : remounted), xp: 2600, scrap: price};
    await page.addInitScript(
      ([k, tier, run]) => {
        if (sessionStorage.getItem(tier)) return;
        sessionStorage.setItem(tier, "1");
        localStorage.setItem(k, JSON.stringify(run));
      },
      [key, tier, hunter],
    );
    await reload();
    if (i === 2) await use();
    else await exchange();
    await onScreen(page, "Hire(0)");
    await menu(String(i + 1), 305, 252 + i * 122);
    await menu("Enter", 1262, 782);
    await inWorld(page);
    const armed = await checkpoint();
    assert.equal(armed.scrap, 0);
    assert.equal(armed.fleet[0].tier, tier);
    assert.equal(armed.fleet[0].hp, hull);
    const session = touch ? await page.context().newCDPSession(page) : null;
    if (touch) {
      // Continuous fire uses the same browser input as the on-screen button.
      const box = await pad("fire").boundingBox();
      await session.send("Input.dispatchTouchEvent", {
        type: "touchStart",
        touchPoints: [{x: box.x + box.width / 2, y: box.y + box.height / 2, id: 0}],
      });
    } else await page.mouse.down();
    await page.waitForTimeout(1200);
    const burst = await checkpoint();
    if (touch) await session.send("Input.dispatchTouchEvent", {type: "touchEnd", touchPoints: []});
    else await page.mouse.up();
    assert.equal(burst.snowmobiles[0], "Riding");
    assert.ok(burst.fleet[0].heat > 0.02);
    assert.deepEqual(burst.mag, armed.mag);
    assert.deepEqual(burst.spare, armed.spare);
    console.log("Armed vehicle", tier, hull, "HP, burst heat", burst.fleet[0].heat);
    await reload();
    const restored = await checkpoint();
    assert.equal(restored.fleet[0].tier, tier);
    assert.equal(restored.scrap, 0);
    if (touch && tier === "Reaver") {
      // Remount from a crouch, accelerate through the gate and brake.
      await use();
      await page.waitForTimeout(240);
      await pad("crouch").tap();
      await use();
      await page.waitForTimeout(240);
      assert.equal(await pad("crouch").textContent(), "Brake");
      assert.equal(await pad("crouch").evaluate(e => e.classList.contains("on")), false);
      const finger = (type, y) =>
        session.send("Input.dispatchTouchEvent", {
          type,
          touchPoints: y ? [{x: 62, y, id: 1}] : [],
        });
      await finger("touchStart", 229);
      await finger("touchMove", 148);
      await page.waitForTimeout(1800);
      await finger("touchEnd");
      await pad("crouch").tap();
      await page.waitForTimeout(550);
      const stopped = await checkpoint();
      assert.ok(stopped.pos[2] < restored.pos[2] - 15);
      assert.equal(await pad("reload").isVisible(), false);
      assert.equal(stopped.snowmobiles[0], "Riding");
      assert.equal(stopped.scrap, 0);
      console.log("Touch drive", Math.round(restored.pos[2] - stopped.pos[2]), "metres");
    }
  }
}

// Interrupt only this browser's asset requests. A failed download should
// never switch renderers, lose progress, or leave the loading screen stuck.
async function networkTest(page) {
  let outage = false;
  let failures = 0;
  let controls = 0;
  await page.route(/\/darkpole_bg\.wasm\?/, route => {
    if (outage) {
      failures++;
      return route.abort("connectionreset");
    }
    if (!route.request().url().includes("retry=")) {
      return route.fulfill({status: 503, body: "Temporary outage"});
    }
    return route.continue();
  });
  await page.route(/\/darkpole\.js\?.*&retry=1$/, route => route.abort("connectionreset"));
  await page.route(/\/touch\.js\?/, route => controls++ ? route.continue() : route.abort("connectionreset"));
  await page.goto(url, {timeout});
  await ready(page);
  assert.equal(page.url(), new URL(url).href);
  if (touch) assert.equal(controls, 2);
  await resume(page);
  await page.keyboard.press("Escape");
  await onScreen(page, "Pause");
  const saved = await read(page);

  outage = true;
  await page.reload();
  await page.waitForSelector('body[data-state="error"]', {timeout});
  assert.equal(failures, 3);
  assert.equal(page.url(), new URL(url).href);
  assert.match(await page.locator("#note").innerText(), /connection/i);
  assert.deepEqual(await read(page), saved);
  outage = false;
  await page.locator("#restart").click();
  await ready(page);
  await resume(page);
  assert.equal((await read(page)).class, saved.class);
  console.log("Passed download retries, bounded outage, retry button and save recovery", url);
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
    if (network) {
      await networkTest(page);
      assert.deepEqual(errors, []);
      return;
    }
    await page.goto(url, {timeout});
    await ready(page);
    const renderer = await page.locator("canvas").getAttribute("data-renderer");
    assert.ok(["webgpu", "webgl"].includes(renderer));
    const test = intro ? introTest
      : weapons ? weaponsTest
      : vehicles ? vehicleTest
      : levels ? levelTest
      : classes ? classTest
      : quests ? questTest
      : shop ? shopTest
      : touch ? touchTest
      : beacon ? beaconTest
      : desktopTest;
    await test(page);
    assert.deepEqual(errors, []);
    console.log("Passed", engine.name(), renderer, test.name, url);
  } finally {
    await browser.close();
  }
}
// Import an older campaign at a liberated town, take Siv's job, drive the
// town snowmobile and walk through her vault. The approach fixture has
// the four sentries already slain so the walking test is independent of FPS.
async function questTest(page) {
  const pad = action => page.locator('[data-pad="' + action + '"]');
  const screen = name => page.waitForSelector('#pad[data-screen="' + name + '"]', {state: "attached"});
  const tap = (x, y) => page.touchscreen.tap(422 + (x - 800) * 390 / 900, y * 390 / 900);
  const play = () => resume(page);
  const playing = async () => {
    if (touch) return screen("Play");
    await wait(page, () => document.pointerLockElement || !document.getElementById("grab").hidden);
    if (await page.isVisible("#grab")) await page.click("#resume");
    await wait(page, () => document.pointerLockElement);
  };
  const pause = async () => {
    await page.keyboard.press("Escape");
    if (touch) await screen("Pause");
    else await wait(page, () => !document.pointerLockElement);
  };
  const use = () => touch ? pad("use").tap() : page.keyboard.press("e");
  const confirm = async () => {
    if (touch) {
      await screen("Conversation(0)");
      await tap(1000, 789);
    } else {
      await wait(page, () => !document.pointerLockElement);
      await page.keyboard.press("Enter");
    }
    await playing();
  };
  const checkpoint = async () => {
    const seconds = (await read(page)).seconds;
    await page.keyboard.press("F5");
    await page.waitForFunction(t => JSON.parse(localStorage.getItem("darkpole/campaign.json")).seconds > t,
      seconds, {timeout});
    return read(page);
  };
  const load = async (name, run) => {
    await page.addInitScript(([name, key, run]) => {
      if (sessionStorage.getItem(name)) return;
      sessionStorage.setItem(name, "1");
      localStorage.setItem(key, JSON.stringify(run));
    }, [name, key, run]);
    await page.reload();
    await ready(page);
    await play();
    await page.waitForTimeout(410);
  };
  await play();
  await pause();
  const legacy = await read(page);
  delete legacy.opening;
  delete legacy.class;
  delete legacy.power;
  delete legacy.stats.revenants;
  delete legacy.quests;
  delete legacy.snowmobiles;
  delete legacy.cold_start;
  delete legacy.fleet;
  legacy.visited[1] = legacy.free[1] = true;
  const town = {pos: [-251.6, 62.316334, 1824.5], seconds: 150, yaw: 3.054, pitch: -.15};
  await load("liberated", {...legacy, ...town});
  await use();
  await confirm();
  const taken = await checkpoint();
  assert.equal(taken.class, "Soldier");
  assert.deepEqual(taken.stats.revenants, Array(13).fill(0));
  assert.equal(taken.power.cooldown, 0);
  assert.ok(taken.quests[0].accepted);
  assert.equal(taken.quests[0].stage, 0);
  assert.deepEqual(taken.waypoint.Quest, [0, [-272, 2088]]);
  assert.deepEqual(taken.snowmobiles, Array(13).fill("InTown"));
  await pause();

  assert.equal(taken.cold_start, "Available");
  const bay = {pos: [-242.87, 62.316334, 1830.04], yaw: -2.5};
  await load("locked-pool", {...taken, ...bay});
  await use();
  const locked = await checkpoint();
  assert.equal(locked.waypoint, "ColdStart");
  assert.equal(locked.scrap, taken.scrap);
  assert.equal(locked.snowmobiles[1], "InTown");
  await pause();

  // The vehicles test plays through the actual unlock at Last Hearth.
  await load("motor-pool", {...taken, ...bay, cold_start: "Complete"});
  await use();
  await onScreen(page,"Hire(1)");
  await menuClick(page,1250,782);
  await playing();
  const riding = await checkpoint();
  assert.equal(riding.scrap, taken.scrap-25);
  assert.equal(riding.snowmobiles[1], "Riding");
  await page.keyboard.down("w");
  await page.waitForTimeout(1470);
  await page.keyboard.up("w");
  await page.waitForTimeout(400);
  const moving = await checkpoint();
  assert.ok(moving.pos[0] > riding.pos[0] + 3);
  assert.ok(moving.pos[2] > riding.pos[2] + 3);
  await use();
  await page.waitForTimeout(300);
  const parked = await checkpoint();
  assert.ok(parked.snowmobiles[1].Parked);
  await pause();

  riding.quests[0].slain[0] = 30;
  await load("cleared", {...riding, pos: [-272, 46.55, 2077], yaw: Math.PI, pitch: -.22});
  // No reloads, level switches or input mode changes from the doorway
  // to the back room and back to the snow.
  const canvas = await page.locator("canvas").elementHandle();
  const walk = async (axis, goal) => {
    let run = await checkpoint();
    for (let i = 0; i < 10; ++i) {
      const d = goal - run.pos[axis];
      if (Math.abs(d) < .95) return run;
      const button = axis === 0 ? d > 0 ? "a" : "d" : d > 0 ? "w" : "s";
      await page.keyboard.down(button);
      await page.waitForTimeout(Math.max(72, Math.abs(d) * 1000 / 5.62));
      await page.keyboard.up(button);
      await page.waitForTimeout(370);
      run = await checkpoint();
    }
    throw new Error("Walk stopped at " + run.pos + " on the way to " + axis + "=" + goal);
  };
  await page.keyboard.down("w");
  await page.waitForTimeout(1650);
  await page.keyboard.up("w");
  await page.waitForTimeout(420);
  const doorway = await checkpoint();
  assert.ok(doorway.snowmobiles[1].Parked, JSON.stringify(doorway.pos));
  const below = await walk(2, 2125);
  assert.ok(below.pos[1] > 34 && below.pos[1] < 35);
  assert.deepEqual(below.waypoint.Quest, [0, [-252, 2165]]);
  if (touch) {
    // The beacon row disappears underground. Tap the new position of
    // the power row in canvas coordinates, independent of the DOM button.
    await tap(112, 167);
    await wait(page, () => JSON.parse(localStorage.getItem("darkpole/campaign.json")).power.active > 0);
  }
  await walk(0, -262);
  await walk(2, 2135);
  await walk(0, -252);
  await walk(2, 2163);
  await use();
  await page.waitForTimeout(420);
  const recovered = await checkpoint();
  assert.equal(recovered.used.length, taken.used.length + 1);
  assert.ok(recovered.waypoint.Quest[1][1] < 1830);
  await walk(2, 2135);
  await walk(0, -262);
  await walk(2, 2125);
  await walk(0, -272);
  const outside = await walk(2, 2084);
  assert.ok(outside.pos[1] > 46 && outside.pos[1] < 47);
  assert.ok(await canvas.evaluate(c => c.isConnected && c === document.querySelector("canvas")));
  await page.keyboard.press("m");
  if (touch) {
    await screen("Map");
    await tap(1320, 617);
  } else {
    await wait(page, () => !document.pointerLockElement);
    await page.keyboard.press("f");
  }
  await playing();
  const home = await checkpoint();
  assert.ok(Math.abs(home.pos[2] - 1826) < .5);
  assert.equal(home.snowmobiles[1], "InTown");
  assert.equal(home.waypoint.Quest[0], 0);
  await use();
  await confirm();
  const paid = await checkpoint();
  assert.equal(paid.quests[0].stage, 1);
  assert.equal(paid.quests[0].accepted, false);
  assert.equal(paid.scrap, outside.scrap + 75);
  assert.equal(paid.xp, outside.xp + 95);
  await pause();
  await page.reload();
  await ready(page);
  await play();
  const saved = await checkpoint();
  assert.deepEqual(saved.quests, paid.quests);
  assert.equal(saved.scrap, paid.scrap);

  // Find the town's snowmobile, then go back to the next job in the log.
  const atlas = async () => {
    if (touch) {
      await pad("map").tap();
      await screen("Map");
    } else {
      await page.keyboard.press("m");
      await wait(page, () => !document.pointerLockElement);
    }
  };
  await atlas();
  if (touch) await tap(1411, 559);
  else await page.keyboard.press("b");
  await playing();
  const marked = await checkpoint();
  assert.equal(marked.waypoint.Snowmobile[0], 1);
  await atlas();
  if (touch) {
    await tap(480, 864);
    await tap(797, 864);
    await screen("Quests");
    await tap(505, 862);
  } else {
    for (const key of ["v", "q", "Enter"]) {
      await page.keyboard.press(key);
      await page.waitForTimeout(180);
    }
  }
  await playing();
  const tracked = await checkpoint();
  assert.deepEqual(tracked.waypoint.Quest, paid.waypoint.Quest);
  assert.equal(tracked.quests[0].accepted, false);
  await pause();

  // Approach the second speaker from the bell, then stage the outdoor
  // rescue with the guards down. A freed captive can finish the trip home
  // during a reload. Each location is taken from the game's actual pin.
  const [x, z] = tracked.waypoint.Quest[1];
  const torvi = {
    pos: [x + (-252 - x) * .24, town.pos[1], z + (1820 - z) * .24],
    yaw: Math.atan2(x + 252, 1820 - z),
    pitch: -.16,
  };
  await load("torvi", {...tracked, ...torvi});
  await use();
  await confirm();
  const second = await checkpoint();
  assert.ok(second.quests[0].accepted);
  const [east, north] = second.waypoint.Quest[1];
  assert.deepEqual([east, north], [-92, 1568]);
  await pause();
  second.quests[0].slain[1] = 30;
  await load("splinter-yard", {...second, pos: [east - 2.3, 0, north], yaw: Math.PI / 2, pitch: -.18});
  await use();
  await page.waitForTimeout(650);
  const freed = await checkpoint();
  assert.equal(freed.used.length, second.used.length + 1);
  assert.deepEqual(freed.waypoint.Quest, tracked.waypoint.Quest);
  await pause();
  await load("homecoming", {...freed, ...torvi});
  await use();
  await confirm();
  const payment = await checkpoint();
  assert.equal(payment.quests[0].stage, 2);
  assert.equal(payment.scrap, freed.scrap + 50);
  assert.equal(payment.xp, freed.xp + 65);
}

// Choose an Engineer, deploy a sentry, mark a high-level biome and
// try to change class at Last Hearth. Use only actions available in the game.
async function classTest(page) {
  const pad = name => page.locator('[data-pad="' + name + '"]');
  const screen = name => onScreen(page, name);
  const input = async (name, x, y) => {
    if (!touch) await page.keyboard.press(name);
    else await page.touchscreen.tap(422 + ((x - 800) * 390) / 900, (y * 390) / 900);
    await page.waitForTimeout(280);
  };
  const playing = () => inWorld(page);
  const pack = async name => {
    await pad("pack").tap();
    await pad(name).tap();
  };
  await input("Enter", 250, 459);
  await screen("Classes");
  await page.keyboard.press("Enter");
  await page.waitForTimeout(240);
  await screen("Classes");
  await input("2", 800, 352);
  await input("Escape", 122, 865);
  await screen("Title");
  assert.equal(await read(page), null);
  await input("3", 540, 719);
  await screen("Classes");
  assert.equal(await read(page), null);
  await input("Enter", 775, 758);
  await playing();
  const initial = await read(page);
  assert.equal(initial.class, "Engineer");
  assert.deepEqual(initial.slots, [1, null, null, null]);
  assert.equal(initial.power.gun, null);
  await oldHearth(page);
  if (touch) await pack("ability");
  else await page.keyboard.press("y");
  await wait(page, () => !!JSON.parse(localStorage.getItem("darkpole/campaign.json")).power.gun);
  const active = await read(page);
  // Depending on frame duration there may have been a few simulation
  // steps between the input edge and the checkpoint.
  assert.ok(active.power.cooldown > 47.8 && active.power.cooldown <= 48);
  assert.ok(active.power.active > 15.8 && active.power.active <= 16);
  assert.notDeepEqual(active.power.gun.pos, active.pos);
  if (touch) await pad("map").tap();
  else await page.keyboard.press("m");
  await screen("Map");
  await input("n", 1066, 865);
  await screen("Biomes");
  await input("ArrowUp", 256, 793);
  await input("Enter", 759, 780);
  await screen("Map");
  const marked = await read(page);
  assert.deepEqual(marked.waypoint, {Site: 17});
  assert.ok(marked.power.active > 0 && marked.power.cooldown > 32);
  await input("Escape", 144, 865);
  await playing();
  if (touch) await pack("skills");
  else await page.keyboard.press("k");
  await screen("Skills");
  await input("Tab", 730, 162);
  await screen("Progression");
  await input("2", 234, 365);
  await input("Enter", 795, 757);
  await screen("Progression");
  await input("Escape", 120, 867);
  await screen("Skills");
  await input("Escape", 120, 867);
  await playing();
  if (touch) await pad("pause").tap();
  else await page.keyboard.press("Escape");
  await screen("Pause");
  const locked = await read(page);
  assert.equal(locked.class, "Engineer");
  assert.ok(locked.power.gun);
  assert.ok(locked.power.cooldown > 0 && locked.power.cooldown <= marked.power.cooldown);
  assert.deepEqual(locked.mag, active.mag);
  assert.equal(locked.version, 2);
  assert.deepEqual(locked.gun_levels.slice(0, 4), [1, 1, 1, 1]);
  assert.equal(locked.scrap, initial.scrap);
  await page.reload();
  await ready(page);
  await resume(page);
  if (touch) await pad("pause").tap();
  else await page.keyboard.press("Escape");
  await screen("Pause");
  const restored = await read(page);
  assert.equal(restored.class, "Engineer");
  assert.ok(restored.power.cooldown > 0 && restored.power.cooldown <= locked.power.cooldown);
  assert.deepEqual(restored.waypoint, marked.waypoint);
  console.log("Mandatory class, sentry, read-only progression and save", restored.class, restored.waypoint);

  // Cancelling replacement must keep the first hunter and their world.
  if (!touch) {
    await input("ArrowUp");
    await input("ArrowUp");
  }
  await input("Enter", 266, 683);
  await screen("Title");
  if (!touch) await input("ArrowDown");
  await input("Enter", 246, 521);
  await screen("Campaigns");
  await input("n", 492, 736);
  await screen("Classes");
  await input("1", 310, 405);
  await input("Enter", 800, 758);
  await screen("Confirm");
  await input("Enter", 790, 594); // Go back is selected by default.
  await screen("Campaigns");
  const preserved = await read(page);
  assert.equal(preserved.class, "Engineer");
  assert.deepEqual(preserved.waypoint, marked.waypoint);

  // A second slot starts from the class lineup, with no default choice.
  await input("ArrowDown", 309, 419);
  await input("Enter", 234, 739);
  await screen("Classes");
  await input("2", 799, 391);
  await input("Enter", 800, 758);
  await playing();
  const second = await page.evaluate(() => JSON.parse(localStorage.getItem("darkpole/slot-2/campaign.json")));
  assert.equal(second.class, "Marksman");
  assert.deepEqual(second.slots, [1, null, null, null]);
  assert.equal(second.opening, "Truck");
  assert.deepEqual(await read(page), preserved);
  console.log("Separate campaigns", preserved.class, second.class);
}

// Leave the Lamp hunter alive in Briar's End. Start one point short
// of level five, then use the actual sentry and checkpoint controls.
async function levelTest(page) {
  const pad = name => page.locator('[data-pad="' + name + '"]');
  const start = () => resume(page);
  await start();
  await page.keyboard.press("Escape");
  await wait(page, () => !document.pointerLockElement);
  const fresh = await read(page);
  delete fresh.opening;
  const near = {
    ...fresh, class: "Engineer", pos: [-252, 62.316334, 1848.1], seconds: 120,
    hp: 106, xp: 1039, yaw: 1.75, pitch: -.05, dead: [0, 1, 2, 3, 4],
  };
  near.visited[1] = true;
  await page.addInitScript(([key, run]) => {
    if (!sessionStorage.getItem("fight")) {
      sessionStorage.setItem("fight", "on");
      localStorage.setItem(key, JSON.stringify(run));
    }
  }, [key, near]);
  await page.reload();
  await ready(page);
  await start();
  if (touch) {
    const row = await pad("power").boundingBox();
    assert.ok(row && Math.abs(row.y + row.height / 2 - 212 * 390 / 900) < 1);
    await pad("power").tap();
  }
  else await page.keyboard.press("y");
  await wait(page, () => JSON.parse(localStorage.getItem("darkpole/campaign.json")).power.gun);
  const deployed = await read(page);
  assert.equal(deployed.xp, near.xp);
  await wait(page, () => JSON.parse(localStorage.getItem("darkpole/campaign.json")).stats.revenants[0] === 1);
  const won = await read(page);
  assert.deepEqual(won.dead, [0, 1, 2, 3, 4, 5]);
  assert.equal(won.stats.slain, fresh.stats.slain + 1);
  assert.equal(won.xp, near.xp + 50 + 65);
  assert.equal(Math.floor(won.xp / 260) + 1, 5);
  assert.deepEqual(won.mag, near.mag);
  assert.ok(won.hp > 0 && won.hp <= 108);
  assert.ok(won.power.active > 0);
  await page.keyboard.press("Escape");
  await page.reload();
  await ready(page);
  await start();
  await page.keyboard.press("Escape");
  await wait(page, () => !document.pointerLockElement);
  const saved = await read(page);
  assert.deepEqual(saved.stats.revenants, won.stats.revenants);
  assert.equal(saved.xp, won.xp);
  assert.equal(saved.class, "Engineer");
  console.log("Lamp hunter defeated, level", Math.floor(saved.xp / 260) + 1, saved.xp, "XP");
}

main().catch(error => {
  console.error(error);
  process.exitCode = 1;
});

// A fresh Engineer plays the convoy and all four Last Hearth assignments.
// No staged positions, experience, kills or quest flags. Recheck the
// position after every leg to account for slower WebGL implementations.
async function introTest(page) {
  const pad = name => page.locator('[data-pad="' + name + '"]');
  const use = () => touch ? pad("use").tap() : page.keyboard.press("e");
  const session = touch ? await page.context().newCDPSession(page) : null;
  const finger = (type, x, y) => session.send("Input.dispatchTouchEvent", {
    type, touchPoints: x === undefined ? [] : [{x, y, id: 1}],
  });
  async function move(button, sprint, until) {
    if (touch) {
      // Start outside the idle stick to centre it at an exact pixel.
      const radius = await page.locator("#stick").evaluate(el => el.clientWidth / 2);
      assert.ok(radius > 0);
      const d = radius * (sprint ? 1.2 : .75);
      const [x, y] = {w: [0, -d], s: [0, d], a: [-d, 0], d: [d, 0]}[button];
      await finger("touchStart", 173, 202);
      await finger("touchMove", 173 + x, 202 + y);
    } else {
      if (sprint) await page.keyboard.down("Shift");
      await page.keyboard.down(button);
    }
    try {
      return await until();
    } finally {
      if (touch) await finger("touchEnd");
      else {
        await page.keyboard.up(button);
        if (sprint) await page.keyboard.up("Shift");
      }
    }
  }
  const stage = async expected => {
    await page.waitForFunction(step => {
      const run = JSON.parse(localStorage.getItem("darkpole/campaign.json"));
      return run.opening === step || run.opening?.[step] !== undefined;
    }, expected, {timeout: expected === "Captain" ? 78000 : 43000});
    const run = await read(page);
    console.log(expected, run.pos.map(Math.round), run.stats.slain, "slain", run.xp, "XP");
    return run;
  };
  const save = async () => {
    const old = await read(page);
    assert.equal(await page.locator("canvas").getAttribute("data-screen"), "Play");
    await page.keyboard.press("F5");
    await page.waitForFunction(time => JSON.parse(localStorage.getItem("darkpole/campaign.json")).seconds > time,
      old.seconds, {timeout: 6500});
    return read(page);
  };
  async function walk(axis, target, margin = .44) {
    let run = await save();
    for (let i = 0; i < 10; ++i) {
      const d = target - run.pos[axis];
      if (Math.abs(d) < margin) return;
      const button = axis === 0 ? (d < 0 ? "a" : "d") : d < 0 ? "w" : "s";
      const speed = 5.62 * (touch ? .75 : 1);
      await move(button, false, () => page.waitForTimeout(Math.max(60, Math.abs(d) * 1000 / speed)));
      await page.waitForTimeout(240);
      run = await save();
    }
    assert.fail("Could not approach " + target + " from " + run.pos);
  }
  async function visit(x, z, next) {
    await walk(0, x);
    await walk(2, z);
    await use();
    if (next) await stage(next);
  }
  await resume(page);
  const board = await stage("Truck");
  assert.equal(board.class, "Engineer");
  assert.deepEqual(board.slots, [1, null, null, null]);
  assert.deepEqual(board.gun_levels, board.ranks);
  assert.deepEqual(board.ranks, [0, 1, ...Array(12).fill(0)]);
  assert.ok(board.pos[2] > 2450 && !board.visited[0]);
  if (touch) {
    assert.ok(await pad("pause").isVisible());
    assert.ok(await pad("fire").isHidden());
    await finger("touchStart", 108, 160);
    await finger("touchMove", 152, 160);
    await finger("touchEnd");
  } else {
    await page.mouse.move(690, 578);
  }
  await page.waitForTimeout(1150);
  const mid = await save();
  assert.ok(mid.pos[2] < board.pos[2]);
  assert.notEqual(mid.yaw, board.yaw);
  await page.reload();
  await ready(page);
  await resume(page);
  const resumed = await read(page);
  assert.equal(resumed.opening, "Truck");
  assert.ok(resumed.seconds >= mid.seconds);
  const hit = await stage("Ambush");
  assert.equal(hit.opening.Ambush.fallen, 0);
  assert.ok(hit.pos[2] > 2355 && hit.pos[2] < 2375);
  await page.waitForTimeout(460);
  if (touch) {
    await pad("fire").tap();
    await pad("power").tap();
  } else {
    await page.mouse.down();
    await page.waitForTimeout(615);
    await page.mouse.up();
    await page.keyboard.press("y");
  }
  const clear = await stage("Escort");
  assert.equal(clear.stats.slain, 4);
  assert.ok(clear.mag[1] < board.mag[1] && !clear.visited[0]);
  assert.equal(clear.drops.length, 1);
  assert.equal(clear.drops[0].id, 0);
  assert.ok(clear.power.gun);
  await move("w", true, () => page.waitForTimeout(4100));
  const marching = await save();
  assert.ok(marching.opening.Escort.column < clear.opening.Escort.column - 5);
  assert.ok(Math.abs(marching.opening.Escort.column + 2160 - marching.pos[2]) < 10);
  await page.reload();
  await ready(page);
  await resume(page);
  const reloaded = await read(page);
  assert.equal(reloaded.stats.slain, 4);
  assert.deepEqual(reloaded.drops, clear.drops);
  const [x, , z] = clear.drops[0].pos;
  await walk(2, z + 2.05, .74);
  await walk(0, x, 1.05);
  await use();
  await wait(page, () => JSON.parse(localStorage.getItem("darkpole/campaign.json")).ranks[0] === 1);
  const salvaged = await read(page);
  assert.deepEqual(salvaged.slots, [1, 0, null, null]);
  assert.equal(salvaged.selected, 0);
  assert.equal(salvaged.mag[0], 30);
  assert.equal(salvaged.drops.length, 0);
  if (touch) await pad("swap").tap();
  else await page.keyboard.press("2");
  const armed = await save();
  assert.equal(armed.selected, 1);
  console.log("Recovered Vigil LV", armed.gun_levels[0], "from raider at", [x, z]);
  await walk(0, 0, 1.1);
  const arrived = await move("w", true, () => stage("Captain"));
  assert.ok(arrived.visited[0] && arrived.cold_start === "Available");
  assert.ok(arrived.snowmobiles.every(s => s === "InTown"));
  await visit(-1.55, 2171.3, "Supplies");
  await visit(4.5, 2169, "Medic");
  // Walk back between the courtyard torches. Striding straight south
  // from the chest can hit the eastern torch at lower frame rates.
  await walk(0, 0);
  await walk(2, 2179.1);
  await visit(-2.6, 2179.1, "Cook");
  await visit(-5.12, 2166.2, "Broth");
  await use();
  await onScreen(page, "Cook");
  if (touch) await menuClick(page, 628, 482);
  else await page.keyboard.press("Enter");
  await inWorld(page);
  const stew = await stage("Guard");
  assert.ok(stew.broth > 0 && stew.stats.meals === 1);
  await walk(0, 0);
  await walk(2, 2179);
  await visit(2.48, 2179, "Watch");
  await walk(0, 0);
  await walk(2, 2144.2);
  await visit(-2.12, 2144.2);
  await wait(page, () => JSON.parse(localStorage.getItem("darkpole/campaign.json")).opening.Watch?.lit === 1);
  await visit(2.24, 2144.2, "Rune");
  const orders = await read(page);
  assert.equal(orders.waypoint, "ColdStart");
  assert.equal(orders.cold_start, "Available");
  await walk(0, -.38);
  await walk(2, 2160.25);
  for (const state of ["Searching", "Complete"]) {
    await use();
    await onScreen(page, "Machinist");
    if (touch) await menuClick(page, 973, 789);
    else await page.keyboard.press("Enter");
    await inWorld(page);
    assert.equal((await read(page)).cold_start, state);
    if (state === "Searching") {
      await walk(2, 2079.4, .63);
      await use();
      await wait(page, () => JSON.parse(localStorage.getItem("darkpole/campaign.json")).cold_start === "Recovered");
      await walk(2, 2160.2);
    }
  }
  const region = await save();
  assert.equal(region.waypoint, null);
  assert.ok(region.xp >= 260 && region.scrap >= 25 && !region.free[1]);
  assert.ok(region.snowmobiles.every(s => s === "InTown"));
  console.log("Cold Start complete at", region.pos, "after", Math.round(region.seconds), "seconds");
}

// Stage a level 17 hunter at Ivar's stall. The UI must gate purchases,
// fill empty slots, keep an existing slot on upgrade and save real builds.
async function weaponsTest(page) {
  const tap = async (x, y) => {
    await menuClick(page, x, y);
    await page.waitForTimeout(285);
  };
  const use = () => touch ? page.locator('[data-pad="use"]').tap() : page.keyboard.press("e");
  await resume(page);
  await page.keyboard.press("Escape");
  await onScreen(page, "Pause");
  const hunter = await read(page);
  assert.deepEqual(hunter.slots, [1, null, null, null]);
  delete hunter.opening;
  hunter.visited[0] = true;
  hunter.ranks[1] = 2;
  Object.assign(hunter, {pos: [5.04, 70, 2171.8], yaw: 0, pitch: -.17, xp: 16 * 260, seconds: 75, scrap: 900});
  await page.addInitScript(([k, run]) => {
    if (sessionStorage.getItem("trade")) return;
    sessionStorage.setItem("trade", "1");
    localStorage.setItem(k, JSON.stringify(run));
  }, [key, hunter]);
  await page.reload();
  await ready(page);
  await resume(page);
  await page.waitForTimeout(360);
  await use();
  await page.waitForTimeout(400);
  if (await page.locator("canvas").getAttribute("data-screen") === "Play") await use();
  await onScreen(page, "Trade(0)");
  const wallet = (await read(page)).scrap;
  const row = n => tap(208, 229 + n * 61);
  const pay = () => tap(1298, 747);
  await row(8); // Furnace requires level 20.
  await pay();
  assert.equal((await read(page)).scrap, wallet);
  await row(6); // Black Glass
  assert.equal((await read(page)).scrap, wallet);
  await pay();
  const bought = await read(page);
  assert.equal(bought.gun_levels[6], 17);
  assert.equal(bought.scrap, wallet - 185);
  assert.deepEqual(bought.slots, [1, 6, null, null]);
  assert.equal(bought.selected, 1);
  await row(3); // Upgrade the pistol in its own slot.
  await pay();
  const better = await read(page);
  assert.equal(better.scrap, bought.scrap - 74);
  assert.equal(better.gun_levels[1], 17);
  assert.equal(better.ranks[1], 2);
  assert.deepEqual(better.slots, bought.slots);
  assert.equal(better.selected, 0);
  await pay();
  assert.deepEqual(await read(page), better);
  await tap(150, 861);
  await inWorld(page);
  await page.reload();
  await ready(page);
  await resume(page);
  const restored = await read(page);
  for (const k of ["slots", "scrap", "gun_levels", "ranks", "mag", "spare"]) {
    assert.deepEqual(restored[k], better[k]);
  }
  console.log("Black Glass and rank 2 Mercy at LV 17", restored.slots, restored.scrap, "scrap left");
}
