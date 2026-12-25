// Touch events use the same Rust buttons, bindings and input edges as a
// mouse. Multiple pointer IDs let the player walk, aim and fire together.
const icons = {
  map: "M2 5 9 2 15 5 22 2V19L15 22 9 19 2 22Z M9 2V19 M15 5V22",
  pack: "M8 6V4L10 2H14L16 4V6 M4 9 7 6H17L20 9V21H4Z M4 13H20 M10 13V16H14V13",
  pause: "M7 4H9V20H7Z M15 4H17V20H15Z",
  jump: "M3 13 12 4 21 13 M12 5V21 M5 21H19",
  aim: "M12 3A9 9 0 1 1 11.99 3 M12 0V7 M12 17V24 M0 12H7 M17 12H24 M11 12H13",
  fire: "M7 15V9Q7 5 12 1Q17 5 17 9V15Z M7 15V20H17V15 M6 23H18 M11 6 10 8V11",
  reload: "M20 11A8 8 0 1 0 19 16 M20 4V11H13",
  heal: "M9 2H15V9H22V15H15V22H9V15H2V9H9Z",
  use: "M9 21 3 13Q3 10 6 12L8 14V5A1.5 1.5 0 0 1 11 5V11 3A1.5 1.5 0 0 1 14 3V11 5A1.5 1.5 0 0 1 17 5V12 8A1.5 1.5 0 0 1 20 8V16L18 21Z",
  crouch: "M15 5A2.5 2.5 0 1 0 15 4.99 M12 9 6 14 15 15 17 21 M12 9 16 12H21 M6 14V18H2",
  brake: "M12 5A7 7 0 1 0 12.01 5 M4 4Q-2 12 4 20 M20 4Q26 12 20 20 M12 8V13 M12 15V17",
  swap: "M2 7H21L16 2 M22 17H3L8 22",
  full: "M3 9V3H9 M15 3H21V9 M21 15V21H15 M9 21H3V15",
};
function control(name, label = "") {
  const button = document.createElement("button");
  button.type = "button";
  button.dataset.pad = name;
  button.ariaLabel = label || name;
  if (icons[name]) {
    button.innerHTML = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="' + icons[name] + '"/></svg>';
  }
  if (label || name === "crouch" || name === "reload") button.append(document.createTextNode(label));
  return button;
}
const keys = { pause: "Escape", map: "KeyM", arsenal: "KeyI", journal: "KeyJ", skills: "KeyK",
  plus: "Equal", minus: "Minus", center: "KeyC", reset: "KeyR" };
const latch = ["aim", "crouch", "scan"];
export function attachPad(game, canvas, {unlockAudio, fullscreen, setCursor}) {
  const pad = document.createElement("aside");
  pad.id = "pad";
  pad.setAttribute("aria-label", "Touch controls");
  const upright = document.createElement("div");
  upright.id = "rotate";
  upright.innerHTML = '<img src="./crest.png" alt=""><strong>Turn your device</strong>' +
    '<p>Play Darkpole in landscape.</p>';
  const stick = document.createElement("div");
  stick.id = "stick";
  stick.innerHTML = "<i></i>";
  const field = document.createElement("div");
  field.id = "field";
  const power = control("power");
  power.ariaLabel = "Use class power";
  power.hidden = true;
  field.append(stick, power);
  const buttons = {};
  for (const name of ["jump", "crouch", "heal", "fire", "reload", "aim", "use", "swap", "pack", "map", "pause"]) {
    buttons[name] = control(name, ["use", "pack"].includes(name) ? name : "");
    field.append(buttons[name]);
  }
  const kit = document.createElement("div");
  kit.id = "kit";
  kit.hidden = true;
  for (const name of ["beacon", "ability", "scan", "scout", "knife", "grenade", "stone", "bait", "arsenal", "skills", "journal"]) {
    kit.append(control(name, name === "ability" ? "Power" : name));
  }
  field.append(kit);
  const zoom = document.createElement("div");
  zoom.id = "mapTools";
  zoom.append(control("plus", "+"), control("minus", "−"), control("center", "You"), control("reset", "All"));
  pad.append(field, upright, zoom);
  if (document.fullscreenEnabled) pad.append(control("full"));
  document.querySelector("main").append(pad);

  const pointers = new Map();
  const portrait = () => innerHeight >= innerWidth;
  const toggled = new Set();
  const menu = () => Array.from(pointers.values()).filter(p => p.action === "menu");
  const radius = () => stick.clientWidth * .5;
  let screen, pinch, powerRow, mountedGuns, passenger;
  function setLatch(name, active) {
    if (active) toggled.add(name);
    else toggled.delete(name);
    field.querySelector('[data-pad="' + name + '"]').classList.toggle("on", active);
    game.touch_action(name, active);
  }
  function releaseStick() {
    stick.style.cssText = "";
    stick.firstChild.style.transform = "";
    game.stick(0, 0);
  }
  function reset() {
    pointers.clear();
    kit.hidden = true;
    pinch = 0;
    for (const name of toggled) setLatch(name, false);
    releaseStick();
    game.button(0, false);
  }
  function sync(page) {
    if (passenger !== game.passenger) {
      passenger = game.passenger;
      field.classList.toggle("passenger", passenger);
      reset();
    }
    const guns = game.mounted_guns;
    const driving = guns !== undefined;
    if (mountedGuns !== guns) {
      mountedGuns = guns;
      for (const name of toggled) setLatch(name, false);
      field.classList.toggle("driving", driving);
      for (const name of ["jump", "aim", "heal", "swap"]) buttons[name].hidden = driving;
      buttons.fire.hidden = driving && !guns;
      buttons.crouch.querySelector("path").setAttribute("d", driving ? icons.brake : icons.crouch);
      for (const [name, label, normal] of [["use", "Park", "Use"], ["crouch", "Brake", ""], ["reload", "Pool", ""]]) {
        buttons[name].lastChild.nodeValue = driving ? label : normal;
        buttons[name].ariaLabel = driving ? label : name;
      }
    }
    const hidePool = driving && !game.at_motor_pool;
    if (buttons.reload.hidden !== hidePool) buttons.reload.hidden = hidePool;
    const row = game.power_row;
    if (row !== powerRow) {
      powerRow = row;
      power.hidden = !row;
      power.style.setProperty("--row", row);
    }
    if (page === screen) return;
    reset();
    pad.dataset.screen = screen = page;
  }

  function moveStick(p, x, y) {
    const dx = x - p.cx, dy = y - p.cy;
    const r = radius();
    const scale = Math.max(r, Math.hypot(dx, dy));
    stick.firstChild.style.transform = 'translate(' + (dx * r / scale) + 'px,' + (dy * r / scale) + 'px)';
    game.stick(dx / scale, -dy / scale);
  }
  function distance() {
    const [a, b] = menu();
    return Math.hypot(a.x - b.x, a.y - b.y);
  }
  function down(e) {
    if (e.pointerType === "mouse" || portrait() || document.body.dataset.state !== "ready") return;
    e.preventDefault();
    unlockAudio();
    const button = e.target.closest("[data-pad]");
    const x = e.clientX, y = e.clientY;
    let action = button?.dataset.pad;
    if (!action) {
      if (!game.playing) action = "menu";
      else if (!passenger && x < innerWidth * .38 && !Array.from(pointers.values()).some(p => p.action === "walk")) action = "walk";
      else action = "look";
    }
    (button || canvas).setPointerCapture(e.pointerId);
    const p = {action, x, y};
    pointers.set(e.pointerId, p);
    if (action !== "pack") kit.hidden = true;
    if (action === "menu") {
      if (menu().length === 1) {
        setCursor(e);
        game.button(0, true);
      } else if (screen === "Map") {
        game.button(0, false);
        pinch = distance();
      }
    } else if (action === "walk") {
      const box = stick.getBoundingClientRect();
      p.cx = box.left + box.width / 2;
      p.cy = box.top + box.height / 2;
      if (Math.hypot(x - p.cx, y - p.cy) > radius() * 1.4) {
        p.cx = x;
        p.cy = y;
        stick.style.left = x + "px";
        stick.style.top = y + "px";
      }
      moveStick(p, x, y);
    } else if (action === "pack") {
      kit.hidden = !kit.hidden;
    } else if (action === "fire") {
      game.button(0, true);
    } else if (action === "swap") {
      game.wheel(1);
    } else if (latch.includes(action)) {
      if (action === "aim") setLatch("scan", false);
      if (action === "scan") setLatch("aim", false);
      setLatch(action, !toggled.has(action));
    } else if (keys[action]) {
      game.key(keys[action], true, false);
    } else if (action !== "look" && action !== "full") {
      if (action === "beacon") {
        setLatch("scan", false);
        setLatch("aim", false);
      }
      game.touch_action(action, true);
    }
  }
  function move(e) {
    const p = pointers.get(e.pointerId);
    if (!p) return;
    const dx = e.clientX - p.x, dy = e.clientY - p.y;
    p.x = e.clientX;
    p.y = e.clientY;
    if (p.action === "walk") moveStick(p, p.x, p.y);
    if (p.action === "look" || p.action === "fire") {
      const sensitivity = 1300 / innerHeight;
      game.look(dx * sensitivity, dy * sensitivity);
    }
    if (p.action === "menu") {
      if (pinch && menu().length >= 2) {
        const length = distance();
        if (Math.abs(Math.log(length / pinch)) > .27) {
          game.wheel(Math.sign(pinch - length));
          pinch = length;
        }
      } else setCursor(e);
    }
  }
  function up(e) {
    const p = pointers.get(e.pointerId);
    if (!p) return;
    pointers.delete(e.pointerId);
    const action = p.action;
    if (action === "walk") releaseStick();
    else if (action === "menu" || action === "fire") {
      pinch = 0;
      game.button(0, false);
    } else if (action === "full" && e.type === "pointerup") {
      fullscreen(!document.fullscreenElement);
    } else if (keys[action]) {
      game.key(keys[action], false, false);
    } else if (!latch.includes(action)) {
      game.touch_action(action, false);
    }
  }
  for (const target of [canvas, pad]) {
    target.addEventListener("pointerdown", down);
    target.addEventListener("pointermove", move);
    target.addEventListener("pointerup", up);
    target.addEventListener("pointercancel", up);
    target.addEventListener("contextmenu", e => e.preventDefault());
  }
  canvas.addEventListener("touchend", unlockAudio, {passive: true});
  return {reset, sync, portrait};
}
