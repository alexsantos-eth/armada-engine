// Mobile browsers keep Web Audio silent until a real tap, and iOS Safari only counts `touchend`
// or `click`. This file (loaded before the miniquad bundle) records every AudioContext the page
// makes, so a tap on "Toca para empezar" can resume the very contexts miniquad plays through.
// The game polls `iso_audio_unlocked` (adapter.js, which asks `isoAudioUnlocked`) and holds the loading screen until it is 1.
(() => {
  const Native = window.AudioContext || window.webkitAudioContext;
  if (!Native) return;
  const contexts = [];
  class Tracked extends Native {
    constructor(...args) {
      super(...args);
      contexts.push(this);
    }
  }
  window.AudioContext = Tracked;
  window.webkitAudioContext = Tracked;

  // iOS routes Web Audio to the "ambient" session, which the silent switch mutes. Safari 17+
  // lets the page ask for "playback"; older ones need a media element playing in the same tap.
  let silence = null;
  const keepOutOfSilentSwitch = () => {
    try {
      if (navigator.audioSession) {
        navigator.audioSession.type = "playback";
        return;
      }
      if (!silence) {
        silence = new Audio(SILENT_WAV);
        silence.loop = true;
        silence.setAttribute("playsinline", "");
      }
      silence.play().catch(() => {});
    } catch {}
  };

  const poke = (context) => {
    try {
      const resumed = context.resume();
      if (resumed && resumed.catch) resumed.catch(() => {});
      const buffer = context.createBuffer(1, 1, 22050);
      const source = context.createBufferSource();
      source.buffer = buffer;
      source.connect(context.destination);
      source.start(0);
    } catch {}
  };

  const unlock = () => {
    keepOutOfSilentSwitch();
    contexts.forEach(poke);
  };

  // The intro video can take the audio session from the contexts; the page calls this when it ends.
  window.isoAudioPoke = unlock;

  // `interrupted` is iOS after a call or a tab switch: the next tap brings it back.
  window.isoAudioUnlocked = () =>
    contexts.length === 0 || contexts.every((context) => context.state === "running");

  // Capture phase and never removed: every tap retries until the contexts really run.
  for (const type of ["touchend", "click", "mouseup", "keydown"]) {
    document.addEventListener(type, unlock, { capture: true });
  }
  document.addEventListener("visibilitychange", () => {
    if (silence) document.hidden ? silence.pause() : silence.play().catch(() => {});
  });

  // 0.1 s of 8 kHz silence.
  const SILENT_WAV =
    "data:audio/wav;base64,UklGRkQDAABXQVZFZm10IBAAAAABAAEAQB8AAEAfAAABAAgAZGF0YSADAACAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgA==";
})();
