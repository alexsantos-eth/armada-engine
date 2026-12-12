const utf8Decoder = new TextDecoder();
const utf8Encoder = new TextEncoder();

importObject.env.iso_storage_get = (keyPtr, keyLength, outputPtr, outputCapacity) => {
  try {
    const key = utf8Decoder.decode(
      new Uint8Array(wasm_memory.buffer, keyPtr, keyLength),
    );
    const value = window.localStorage.getItem(key);
    if (value === null) {
      return -1;
    }
    const encoded = utf8Encoder.encode(value);
    if (encoded.length > outputCapacity) {
      return -2;
    }
    new Uint8Array(wasm_memory.buffer, outputPtr, encoded.length).set(encoded);
    return encoded.length;
  } catch {
    return -1;
  }
};

importObject.env.iso_pointer_coarse = () => {
  try {
    const coarse =
      (window.matchMedia && window.matchMedia("(pointer: coarse)").matches) ||
      navigator.maxTouchPoints > 0;
    return coarse ? 1 : 0;
  } catch {
    return 0;
  }
};

// 1 once the page's audio contexts are running (see audio-unlock.js) and the player has tapped
// since the download ended (see index.html); the loading screen waits for it, so the tap that
// starts the intro video is the tap that unlocks the sound.
importObject.env.iso_audio_unlocked = () => {
  try {
    const running = window.isoAudioUnlocked === undefined || window.isoAudioUnlocked();
    const tapped = window.isoTapped === undefined || window.isoTapped();
    return running && tapped ? 1 : 0;
  } catch {
    return 1;
  }
};

// The download is done: the page plays the intro video (see index.html); the game waits for it.
importObject.env.iso_loading_done = () => {
  try {
    window.isoLoadingDone && window.isoLoadingDone();
  } catch {}
};

// The game asks for the intro video as soon as it boots, so it downloads with the rest of the
// game; it holds the end of its loading until the video is here.
importObject.env.iso_intro_start = () => {
  try {
    window.isoIntroStart && window.isoIntroStart();
  } catch {}
};

// The world is on screen: the video fades into it.
importObject.env.iso_intro_reveal = () => {
  try {
    window.isoIntroReveal && window.isoIntroReveal();
  } catch {}
};

importObject.env.iso_intro_ready = () => {
  try {
    return window.isoIntroReady === undefined || window.isoIntroReady() ? 1 : 0;
  } catch {
    return 1;
  }
};

importObject.env.iso_intro_finished = () => {
  try {
    return window.isoIntroFinished === undefined || window.isoIntroFinished() ? 1 : 0;
  } catch {
    return 1;
  }
};

importObject.env.iso_route_path = (outputPtr, outputCapacity) => {
  try {
    const encoded = utf8Encoder.encode(window.location.pathname);
    if (encoded.length > outputCapacity) {
      return -2;
    }
    new Uint8Array(wasm_memory.buffer, outputPtr, encoded.length).set(encoded);
    return encoded.length;
  } catch {
    return -1;
  }
};

importObject.env.iso_storage_set = (keyPtr, keyLength, valuePtr, valueLength) => {
  try {
    const key = utf8Decoder.decode(
      new Uint8Array(wasm_memory.buffer, keyPtr, keyLength),
    );
    const value = utf8Decoder.decode(
      new Uint8Array(wasm_memory.buffer, valuePtr, valueLength),
    );
    window.localStorage.setItem(key, value);
    return 1;
  } catch {
    return 0;
  }
};

const FRAME_PACING_DEFAULT_FPS = 60;
const DISPLAY_SAMPLE_COUNT = 8;
const MIN_DISPLAY_GAP_MS = 0.5;
const MAX_DISPLAY_GAP_MS = 40;

const framePacingFps = (() => {
  try {
    const requested = new URL(window.location.href).searchParams.get("fps");
    if (requested === null) {
      return FRAME_PACING_DEFAULT_FPS;
    }
    const parsed = Number.parseFloat(requested);
    return Number.isFinite(parsed) && parsed >= 0
      ? parsed
      : FRAME_PACING_DEFAULT_FPS;
  } catch {
    return FRAME_PACING_DEFAULT_FPS;
  }
})();
const targetFrameMs = framePacingFps > 0 ? 1000 / framePacingFps : 0;

let frameTimestampSeconds = 0;
let lastRawMs = null;
let lastDeliveredMs = null;
let displayFrameMs = targetFrameMs;
const displayGaps = [];

const observeDisplay = (timestampMs) => {
  if (lastRawMs !== null) {
    const gap = timestampMs - lastRawMs;
    if (gap > MIN_DISPLAY_GAP_MS && gap < MAX_DISPLAY_GAP_MS) {
      displayGaps.push(gap);
      if (displayGaps.length > DISPLAY_SAMPLE_COUNT) {
        displayGaps.shift();
      }
      displayFrameMs = Math.min(...displayGaps);
    }
  }
  lastRawMs = timestampMs;
};

const PACING_HEADROOM = 0.6;

const tooEarly = (timestampMs) => {
  if (targetFrameMs <= 0 || lastDeliveredMs === null) {
    return false;
  }
  if (displayFrameMs > targetFrameMs * PACING_HEADROOM) {
    return false;
  }
  return timestampMs - lastDeliveredMs < targetFrameMs - displayFrameMs / 2;
};

const nativeRequestAnimationFrame = window.requestAnimationFrame.bind(window);
const nativeCancelAnimationFrame = window.cancelAnimationFrame.bind(window);
const liveFrames = new Map();
let nextFrameHandle = 1;

window.requestAnimationFrame = (callback) => {
  const handle = nextFrameHandle;
  nextFrameHandle += 1;
  const step = (timestampMs) => {
    observeDisplay(timestampMs);
    if (tooEarly(timestampMs)) {
      liveFrames.set(handle, nativeRequestAnimationFrame(step));
      return;
    }
    liveFrames.delete(handle);
    lastDeliveredMs = timestampMs;
    frameTimestampSeconds = timestampMs / 1000;
    callback(timestampMs);
  };
  liveFrames.set(handle, nativeRequestAnimationFrame(step));
  return handle;
};

window.cancelAnimationFrame = (handle) => {
  const native = liveFrames.get(handle);
  if (native === undefined) {
    return;
  }
  liveFrames.delete(handle);
  nativeCancelAnimationFrame(native);
};

importObject.env.iso_frame_timestamp = () => frameTimestampSeconds;

try {
  // Every page load is a fresh world that is never saved, unless the URL carries `?keep`.
  const keep = new URL(window.location.href).searchParams.has("keep");
  window.localStorage.setItem("saves/iso_flush", keep ? "0" : "1");
} catch {}

try {
  const onMaker = window.location.pathname.replace(/\/+$/, "") === "/maker";
  if (!onMaker && new URL(window.location.href).searchParams.has("fresh")) {
    window.localStorage.removeItem("saves/iso_save.json");
    const words = new Uint32Array(2);
    window.crypto.getRandomValues(words);
    const seed = (BigInt(words[0]) << 32n) | BigInt(words[1]);
    window.localStorage.setItem("saves/iso_fresh_seed", seed.toString());
  }
} catch {}

const wasmUrl = new URL("iso-core.wasm", document.baseURI);
if (location.hostname === "127.0.0.1" || location.hostname === "localhost") {
  wasmUrl.searchParams.set("dev", Date.now().toString());
}
load(wasmUrl.href);
