#!/usr/bin/env node
// Regenerates the game's sound effects as WAV files for the Rust client.
//
// The `.strudel` files are the source of truth and live in `lib/music/`. They are rendered
// here with superdough — the same audio engine the Strudel REPL uses — to 16-bit stereo PCM,
// and written to `lib/content/sounds/<name>.wav`, which `lib/scripts/build-web.sh` copies
// into the deployed site and the native bundle ships as a resource.
//
// Usage: npm ci && npm run render [-- name ...]
//
// With names, only those sounds are rendered, so adding one does not re-roll the noise of the
// others.
import { readFile, writeFile, mkdir, readdir } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { renderPattern } from './src/offline.mjs';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const SOURCE_DIR = path.join(ROOT, 'lib/music');
const OUT_DIR = path.join(ROOT, 'lib/content/sounds');

const CPS = 1;
const SAMPLE_RATE = 48000;
const MIN_PEAK = 0.001;

const SOUNDS = [
  ['jump', 1],
  ['air-jump', 1],
  ['land', 1],
  ['skid', 1],
  ['climb', 1],
  ['walk-dirt', 1],
  ['walk-grass', 1],
  ['walk-sand', 1],
  ['walk-stone', 1],
  ['walk-snow', 1],
  ['run-dirt', 1],
  ['run-grass', 1],
  ['run-sand', 1],
  ['run-stone', 1],
  ['run-snow', 1],
  ['jetpack', 1],
  ['harvest-hit', 1],
  ['harvest-fell', 1],
  ['item-drop', 1],
  ['item-collect', 1],
  ['inventory-open', 1],
  ['inventory-close', 1],
  ['rabbit-hop', 1],
  ['crab-step', 1],
  ['bird-call-1', 1],
  ['bird-call-2', 1],
  ['bird-call-3', 1],
  ['bump', 1],
  ['crickets', 2],
  ['inventory-full', 1],
  ['jetpack-on', 1],
  ['jetpack-off', 1],
  ['save', 1],
  ['shop-buy', 1],
  ['shop-sell', 1],
  ['throw', 1],
  ['dart-shot', 1],
  ['boulder-shot', 1],
  ['boulder-burst', 1],
  ['wisp-leap', 1],
  ['wisp-strike', 1],
  ['flame-breath', 1],
  ['bolt', 1],
  ['boon', 1],
  ['raider-burst', 1],
  ['tower-ready', 1],
  ['nova', 1],
  ['raider-hit', 1],
  ['raider-fall', 1],
  ['spark-collect', 1],
  ['player-hurt', 1],
  ['player-fall', 1],
  ['level-up', 1],
  ['upgrade', 1],
  ['raid-horn', 1],
  ['raid-cleared', 1],
  ['tower-build', 1],
  ['gate-swing', 1],
  ['tower-fall', 1],
  ['walk-ice', 1],
  ['run-ice', 1],
  ['wind', 4],
  ['geyser', 2],
  ['waves', 8],
  ['flies', 2],
];

const only = process.argv.slice(2);
for (const name of only) {
  if (!SOUNDS.some(([known]) => known === name)) {
    console.error(`unknown sound: ${name}`);
    process.exit(1);
  }
}

function encodeWav({ left, right, sampleRate }) {
  const numChannels = 2;
  const frames = Math.min(left.length, right.length);
  const dataBytes = frames * numChannels * 2;
  const buffer = Buffer.alloc(44 + dataBytes);
  buffer.write('RIFF', 0, 'ascii');
  buffer.writeUInt32LE(36 + dataBytes, 4);
  buffer.write('WAVE', 8, 'ascii');
  buffer.write('fmt ', 12, 'ascii');
  buffer.writeUInt32LE(16, 16);
  buffer.writeUInt16LE(1, 20);
  buffer.writeUInt16LE(numChannels, 22);
  buffer.writeUInt32LE(sampleRate, 24);
  buffer.writeUInt32LE(sampleRate * numChannels * 2, 28);
  buffer.writeUInt16LE(numChannels * 2, 32);
  buffer.writeUInt16LE(16, 34);
  buffer.write('data', 36, 'ascii');
  buffer.writeUInt32LE(dataBytes, 40);
  let offset = 44;
  for (let i = 0; i < frames; i++) {
    for (const channel of [left, right]) {
      const s = Math.max(-1, Math.min(1, channel[i]));
      buffer.writeInt16LE(s < 0 ? Math.round(s * 0x8000) : Math.round(s * 0x7fff), offset);
      offset += 2;
    }
  }
  return buffer;
}

const failures = [];

await mkdir(OUT_DIR, { recursive: true });

for (const [name, cycles] of SOUNDS) {
  if (only.length > 0 && !only.includes(name)) continue;
  const source = path.join(SOURCE_DIR, `${name}.strudel`);
  let code;
  try {
    code = await readFile(source, 'utf8');
  } catch {
    failures.push(`${name}: source file not found: ${source}`);
    continue;
  }
  const duration = cycles / CPS;
  try {
    const { left, right, sampleRate } = await renderPattern(code, { duration, cps: CPS, sampleRate: SAMPLE_RATE });
    let peak = 0;
    for (let i = 0; i < left.length; i++) {
      const a = Math.abs(left[i]);
      if (a > peak) peak = a;
      const b = Math.abs(right[i]);
      if (b > peak) peak = b;
    }
    if (!(peak > MIN_PEAK)) {
      failures.push(`${name}: rendered essentially silent (peak ${peak}); the pattern was not understood?`);
      continue;
    }
    const wav = encodeWav({ left, right, sampleRate });
    const out = path.join(OUT_DIR, `${name}.wav`);
    await writeFile(out, wav);
    console.log(`${name}.wav\t${(wav.length / 1024).toFixed(1)} kB\tpeak ${(20 * Math.log10(peak)).toFixed(1)} dB`);
  } catch (err) {
    failures.push(`${name}: ${err.message}`);
  }
}

if (failures.length > 0) {
  console.error('\nFailed to render:');
  for (const failure of failures) console.error(`  - ${failure}`);
  process.exit(1);
}

const expected = new Set(SOUNDS.map(([name]) => `${name}.wav`));
for (const entry of await readdir(OUT_DIR)) {
  if (entry.endsWith('.wav') && !expected.has(entry)) {
    console.warn(`note: stale file kept in ${OUT_DIR}: ${entry}`);
  }
}
