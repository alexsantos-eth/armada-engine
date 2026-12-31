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

importObject.env.iso_cloud_status = () => (window.isoCloud ? window.isoCloud.status() : 0);

importObject.env.iso_cloud_login = () => {
  if (window.isoCloud) window.isoCloud.login();
};

importObject.env.iso_cloud_logout = () => {
  if (window.isoCloud) window.isoCloud.logout();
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

// The download is done: from now on a tap counts for "Toca para empezar" (see index.html).
importObject.env.iso_loading_done = () => {
  try {
    window.isoLoadingDone && window.isoLoadingDone();
  } catch {}
};

// "Creativo": the loading screen's second button opens the editor.
importObject.env.iso_open_maker = () => {
  try {
    window.location.assign("/maker");
  } catch {}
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
  // The game speaks Spanish unless the address asks for another language with `?lang=`.
  const asked = new URL(window.location.href).searchParams.get("lang");
  const tags = asked ? [asked] : [];
  window.localStorage.setItem("saves/iso_lang", tags.join(","));
  const first = tags.map((tag) => tag.slice(0, 2).toLowerCase()).find((tag) => tag === "es" || tag === "en");
  document.documentElement.lang = first || "es";
} catch {}

try {
  // The game is saved by default; the URL carries `?flush` for a throwaway world that is never saved.
  const flush = new URL(window.location.href).searchParams.has("flush");
  window.localStorage.setItem("saves/iso_flush", flush ? "1" : "0");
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
(window.isoCloudReady || Promise.resolve()).then(() => load(wasmUrl.href));
