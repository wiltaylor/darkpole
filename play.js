// Browser services for the Rust game. Keep relative URLs so the same
// bundle can live at /, on GitHub Pages or under another project path.
const element = id => document.getElementById(id);
const canvas = element("game");
const grab = element("grab");
const body = document.body;
const query = new URLSearchParams(location.search);
const version = "?v=" + body.dataset.build;
const forceGL = query.get("renderer") === "webgl";
const touch = query.has("touch") ? query.get("touch") === "1" : matchMedia("(pointer: coarse)").matches;
if (touch) {
  body.classList.add("touch");
  element("note").textContent = "Touch controls    ◆    Play in landscape";
}
const locked = () => document.pointerLockElement === canvas;
const paint = () => new Promise(resolve => requestAnimationFrame(resolve));

let game, previous, sound, nextSound, audioTimer, alertTimer, captureTimer, pad;
let stopped = false, blurred = false, sizing = true, freeLook = false, changingScreen = false;
const arrows = new Set();

function progress(fraction, message) {
  body.style.setProperty("--progress", String(fraction));
  element("status").textContent = message;
}

function notify(message, duration = 4000) {
  const banner = element("alert");
  banner.textContent = message;
  banner.hidden = false;
  clearTimeout(alertTimer);
  alertTimer = setTimeout(() => banner.hidden = true, duration);
}

class DownloadError extends Error {}

function stop(error) {
  if (stopped) return;
  stopped = true;
  clearInterval(audioTimer);
  clearTimeout(captureTimer);
  releasePointer();
  if (sound) sound.close().catch(() => {});
  grab.hidden = true;
  element("alert").hidden = true;
  if (error) {
    console.error("Darkpole", error);
    // A failed WebGPU canvas cannot change its context type. A single
    // clean navigation also releases its device and WASM allocation.
    if (!(error instanceof DownloadError) && !forceGL && (!game || canvas.dataset.renderer === "webgpu") && navigator.gpu) {
      try { game?.checkpoint(); } catch { /* The WASM instance may have failed. */ }
      const retry = new URL(location.href);
      retry.searchParams.set("renderer", "webgl");
      location.replace(retry.href);
      return;
    }
  }
  body.dataset.state = error ? "error" : "closed";
  progress(1, error ? "The game could not run" : "The watch has ended");
  const message = error instanceof DownloadError
    ? "The game download was interrupted. Check your connection and try again."
    : error
      ? "Reload with hardware acceleration enabled in a desktop browser that supports WebGPU or WebGL 2."
      : "Return to the Pole whenever you’re ready.";
  element("note").textContent = navigator.onLine ? message : "Check your connection, then try again.";
  const restart = element("restart");
  restart.textContent = error ? "Try again" : "Play again";
  restart.hidden = false;
  restart.onclick = () => location.reload();
  restart.focus();
}

function resize() {
  const width = canvas.clientWidth, height = canvas.clientHeight;
  if (!width || !height) return;
  // Keep the HUD sharp independently of the in-game 3D render scale.
  const ratio = Math.min(devicePixelRatio || 1, (touch ? 1440 : 1920) / width, (touch ? 810 : 1080) / height);
  const w = Math.max(1, Math.round(width * ratio));
  const h = Math.max(1, Math.round(height * ratio));
  sizing = false;
  if (canvas.width === w && canvas.height === h) return;
  canvas.width = w;
  canvas.height = h;
  game?.resize(w, h);
}

// Schedule short stereo buffers with the browser clock so display refresh
// rate never changes the pitch of the procedural score or weapon cues.
function mix() {
  if (!sound || sound.state !== "running" || stopped || blurred) return;
  const now = sound.currentTime;
  if (nextSound < now) nextSound = now + .008;
  while (nextSound < now + .085) {
    const samples = sound.createBuffer(2, 1024, sound.sampleRate);
    game.sound(samples.getChannelData(0), samples.getChannelData(1));
    const source = sound.createBufferSource();
    source.buffer = samples;
    source.connect(sound.destination);
    source.start(nextSound);
    nextSound += samples.duration;
  }
}

function unlockAudio() {
  if (sound === null) return;
  if (!sound) {
    try {
      sound = new AudioContext({ latencyHint: "interactive" });
      nextSound = sound.currentTime;
      game.enable_audio(sound.sampleRate);
      audioTimer = setInterval(mix, 18);
      mix();
    } catch {
      sound = null;
      notify("Audio unavailable. Playing in silence.");
      return;
    }
  }
  if (sound.state === "suspended") sound.resume().catch(() => {});
}

function offerCapture() {
  if (stopped || !game.playing || locked() || freeLook || blurred) return;
  grab.hidden = false;
  element("resume").focus({preventScroll: true});
}

// The browser can dispatch pointerlockchange *after* a quick interaction
// has already returned from a menu. Only an unsolicited unlock is a pause.
let releasing = false;
function releasePointer() {
  if (!locked() || releasing) return;
  releasing = true;
  document.exitPointerLock();
}
function capture() {
  if (releasing || touch || freeLook || locked() || !game.playing || stopped) return;
  clearTimeout(captureTimer);
  canvas.focus({preventScroll: true});
  // Safari and older browsers signal completion with an event only.
  try {
    canvas.requestPointerLock()?.catch(offerCapture);
    captureTimer = setTimeout(offerCapture, 500);
  } catch {
    offerCapture();
  }
}

function focus(active) {
  if (stopped) return;
  blurred = !active;
  previous = performance.now();
  arrows.clear();
  game.focus(active);
  pad?.reset();
  if (!active) {
    grab.hidden = true;
    releasePointer();
    sound?.suspend().catch(() => {});
  } else if (sound) {
    sound.resume().catch(() => {});
  }
}

function pause() {
  if (!game.playing || stopped) return;
  // The browser may consume Escape entirely when releasing the mouse.
  game.focus(false);
  if (!blurred) game.focus(true);
  arrows.clear();
  grab.hidden = true;
  releasePointer();
}

async function fullscreen(active) {
  if (changingScreen || active === !!document.fullscreenElement) return;
  changingScreen = true;
  try {
    if (active) await document.documentElement.requestFullscreen();
    else await document.exitFullscreen();
  } catch {
    notify("Fullscreen unavailable. You can still play in this window.");
  } finally {
    changingScreen = false;
    game.fullscreen = !!document.fullscreenElement;
  }
}

function setCursor(event) {
  const rect = canvas.getBoundingClientRect();
  game.cursor((event.clientX - rect.left) * canvas.width / rect.width,
              (event.clientY - rect.top) * canvas.height / rect.height);
}

function bindInput() {
  window.addEventListener("blur", () => focus(false));
  window.addEventListener("focus", () => focus(!document.hidden));
  document.addEventListener("visibilitychange", () => focus(!document.hidden && document.hasFocus()));
  window.addEventListener("pagehide", () => {
    if (!stopped) game.checkpoint();
  });
  window.addEventListener("resize", () => sizing = true);
  document.addEventListener("fullscreenchange", () => {
    game.fullscreen = !!document.fullscreenElement;
    sizing = true;
  });
  document.addEventListener("pointerlockchange", () => {
    if (stopped) return;
    if (locked()) {
      if (!game.playing || blurred) releasePointer();
      grab.hidden = true;
      previous = performance.now();
    } else if (releasing) {
      releasing = false;
      if (!blurred && game.playing) capture();
    } else if (!freeLook) {
      pause();
    }
  });
  document.addEventListener("pointerlockerror", offerCapture);
  element("resume").onclick = capture;
  element("unlocked").onclick = () => {
    freeLook = true;
    grab.hidden = true;
    canvas.focus();
    previous = performance.now();
    notify("Use the arrow keys to turn and the mouse to aim. Esc pauses.", 5500);
  };
  canvas.addEventListener("contextmenu", e => e.preventDefault());
  canvas.addEventListener("mousedown", e => {
    if (stopped) return;
    e.preventDefault();
    canvas.focus({preventScroll: true});
    unlockAudio();
    if (game.playing && !locked() && !freeLook && !touch) {
      capture();
      return;
    }
    if (!game.playing) setCursor(e);
    game.button(e.button, true);
  });
  window.addEventListener("mouseup", e => {
    if (!stopped) game.button(e.button, false);
  });
  document.addEventListener("mousemove", e => {
    if (stopped) return;
    if (locked() || (game.playing && freeLook)) game.look(e.movementX, e.movementY);
    else if (e.target === canvas) setCursor(e);
  });
  canvas.addEventListener("wheel", e => {
    if (stopped) return;
    e.preventDefault();
    game.wheel(Math.sign(e.deltaY));
  }, { passive: false });
  function keyboard(e) {
    if (stopped || e.metaKey || e.altKey || e.code === "F12") return;
    const down = e.type === "keydown";
    if (down && !e.repeat) unlockAudio();
    if (e.code === "Escape" && game.playing) {
      if (down && !e.repeat) pause();
      return;
    }
    if (!grab.hidden) return;
    if (e.code === "F11") {
      e.preventDefault();
      if (down && !e.repeat) fullscreen(!document.fullscreenElement);
      return;
    }
    e.preventDefault();
    if (game.playing && e.code.startsWith("Arrow") && freeLook) {
      if (down) arrows.add(e.code);
      else arrows.delete(e.code);
    } else {
      game.key(e.code, down, e.repeat);
    }
  }
  window.addEventListener("keydown", keyboard);
  window.addEventListener("keyup", keyboard);
}

// Announce menu transitions without rebuilding the label during combat.
const titleLabel = canvas.ariaLabel;
function syncScreen() {
  const screen = game.playing ? "Play" : game.screen;
  if (canvas.dataset.screen !== screen) {
    canvas.dataset.screen = screen;
    if (screen === "Title") canvas.ariaLabel = titleLabel;
    else if (screen === "Classes") canvas.ariaLabel =
      "Choose your permanent class. Press 1 for Soldier, 2 for Marksman or 3 for Engineer. Enter begins the campaign. Escape cancels.";
    else if (screen.startsWith("Hire(")) canvas.ariaLabel =
      "Snowmobile hire. Press 1 through 4 to preview a model. Enter pays for the selected model. Escape cancels.";
    else canvas.ariaLabel = "Darkpole. " + screen.split("(")[0];
  }
  pad?.sync(screen);
}

function frame(time) {
  if (stopped) return;
  try {
    if (sizing) resize();
    const playing = game.playing;
    if (pad?.portrait()) {
      if (playing) pause();
      previous = time;
    } else if (game.ready(false) && (!playing || locked() || freeLook || touch)) {
      const elapsed = Math.max(.0001, (time - previous) * .001);
      previous = time;
      if (playing && arrows.size) {
        const step = Math.min(.1, elapsed) * 1020;
        game.look((arrows.has("ArrowRight") - arrows.has("ArrowLeft")) * step,
                  (arrows.has("ArrowDown") - arrows.has("ArrowUp")) * step);
      }
      if (!game.frame(elapsed)) return stop();
      syncScreen();
      if (game.playing !== playing) {
        arrows.clear();
        if (game.playing) capture();
        else releasePointer();
      }
      if (game.fullscreen !== !!document.fullscreenElement) fullscreen(game.fullscreen);
    }
    requestAnimationFrame(frame);
  } catch (error) {
    stop(error);
  }
}

// A network handover can interrupt either the module request or the stream
// being compiled. A fresh URL avoids reusing a rejected dynamic import.
async function loadAsset(load) {
  for (let attempt = 0; ; attempt++) {
    const controller = new AbortController();
    const suffix = version + (attempt ? "&retry=" + attempt : "");
    try {
      return await load(suffix, controller.signal);
    } catch (error) {
      controller.abort();
      if (!(error instanceof TypeError || error instanceof DownloadError)) throw error;
      if (attempt === 2) throw new DownloadError(error.message, {cause: error});
      progress(.05, "Reconnecting to the North Pole");
      await new Promise(resolve => setTimeout(resolve, attempt ? 1800 : 600));
    }
  }
}

async function download(suffix, signal) {
  const response = await fetch("./darkpole_bg.wasm" + suffix, {signal});
  if (!response.ok) throw new DownloadError("Game download failed. HTTP " + response.status);
  if (!window.TransformStream || !response.body) return response;
  const size = Number(body.dataset.bytes);
  let received = 0;
  const stream = response.body.pipeThrough(new TransformStream({
    transform(block, controller) {
      controller.enqueue(block);
      received += block.byteLength;
      progress(.05 + .61 * Math.min(received / size, 1), "Loading the game");
    }
  }));
  return new Response(stream, { headers: { "Content-Type": "application/wasm" } });
}

async function start() {
  const module = await loadAsset(async (suffix, signal) => {
    const [bindings, bytes] = await Promise.all([import("./darkpole.js" + suffix), download(suffix, signal)]);
    await bindings.default({module_or_path: bytes});
    return bindings;
  });
  progress(.72, "Building the North Pole");
  await paint();
  await paint();
  resize();
  game = await module.launch(canvas, forceGL, touch);
  canvas.dataset.renderer = game.webgl ? "webgl" : "webgpu";
  progress(.93, "Lighting Last Hearth");
  game.frame(.016);
  const first = performance.now();
  do {
    await paint();
    if (performance.now() - first > 16000) throw new Error("First frame timed out");
  } while (!game.ready(true));
  progress(1, "Last Hearth");
  if (touch) {
    const {attachPad} = await loadAsset(suffix => import("./touch.js" + suffix));
    pad = attachPad(game, canvas, {unlockAudio, fullscreen, setCursor});
  }
  syncScreen();
  bindInput();
  canvas.focus({preventScroll: true});
  body.dataset.state = "ready";
  if (game.temporary) notify("Site data is blocked. Your saves will last until you leave this page.", 7000);
  previous = performance.now();
  requestAnimationFrame(frame);
}

// Rust panics in an async export can reject a promise outside start().
window.addEventListener("unhandledrejection", e => stop(e.reason));
canvas.addEventListener("webglcontextlost", () => stop(new Error("WebGL context lost")));
start().catch(stop);
