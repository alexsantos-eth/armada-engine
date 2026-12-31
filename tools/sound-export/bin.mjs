#!/usr/bin/env node
import { readFile, writeFile, mkdir, readdir } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { patchDependencies } from './src/patch-deps.mjs';

const USAGE = 'usage: armada-sound-export [--src DIR] [--out DIR] [--manifest FILE] [name ...]';

/** Reads `--flag value` options and returns them with the remaining positional names. */
function parseArgs(argv) {
  const options = { src: 'lib/music', out: 'lib/content/sounds', manifest: null };
  const names = [];
  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (arg === '-h' || arg === '--help') {
      console.log(USAGE);
      process.exit(0);
    }
    if (arg.startsWith('--')) {
      const key = arg.slice(2);
      if (!(key in options) || argv[i + 1] === undefined) {
        console.error(USAGE);
        process.exit(1);
      }
      options[key] = argv[++i];
    } else {
      names.push(arg);
    }
  }
  return { options, names };
}

const { options, names: only } = parseArgs(process.argv.slice(2));
const SOURCE_DIR = path.resolve(options.src);
const OUT_DIR = path.resolve(options.out);
const manifest = JSON.parse(await readFile(path.resolve(options.manifest ?? path.join(options.src, 'sounds.json')), 'utf8'));
const CPS = manifest.cps ?? 1;
const SAMPLE_RATE = manifest.sampleRate ?? 48000;
const MIN_PEAK = 0.001;
const SOUNDS = Object.entries(manifest.sounds);

patchDependencies();
const { renderPattern } = await import('./src/offline.mjs');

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
