// Sample banks for the offline renderer.
//
// Strudel's REPL preloads banks of recorded samples; the renderer loads only the ones whose
// licence lets the rendered WAVs be redistributed (see README.md, "Sample banks"). Banks are
// fetched once from GitHub and kept in `~/.cache/armada-sound-export/banks`, so later renders work offline.
import { createHash } from 'node:crypto';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';

const CACHE_DIR = path.join(process.env.XDG_CACHE_HOME ?? path.join(os.homedir(), '.cache'), 'armada-sound-export', 'banks');

// Banks the sounds may use. Each entry is a strudel sample map (JSON with `_base`).
export const BANKS = [
  {
    name: 'vcsl',
    // Versioned Community Sample Library, Creative Commons 0 (public domain): free to bundle.
    map: 'https://raw.githubusercontent.com/felixroos/dough-samples/main/vcsl.json',
  },
];

const realFetch = globalThis.fetch.bind(globalThis);

async function cachedFetch(input, init) {
  const url = typeof input === 'string' ? input : input.url;
  if (!url.startsWith('https://raw.githubusercontent.com/')) return realFetch(input, init);
  const file = path.join(CACHE_DIR, createHash('sha1').update(url).digest('hex') + path.extname(new URL(url).pathname));
  try {
    return new Response(await readFile(file));
  } catch {
    // not cached yet
  }
  const res = await realFetch(input, init);
  if (!res.ok) return res;
  const bytes = Buffer.from(await res.arrayBuffer());
  await mkdir(CACHE_DIR, { recursive: true });
  await writeFile(file, bytes);
  return new Response(bytes);
}

export async function loadBanks(samples) {
  globalThis.fetch = cachedFetch;
  for (const bank of BANKS) {
    await samples(bank.map);
  }
}
