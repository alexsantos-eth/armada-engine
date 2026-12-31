// Applies, in place and idempotently, the three fixes our dependencies need to render offline in Node.
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));

function findPackage(name, optional = false) {
  for (let dir = HERE; ; dir = path.dirname(dir)) {
    const candidate = path.join(dir, 'node_modules', name);
    if (existsSync(path.join(candidate, 'package.json'))) return candidate;
    if (path.dirname(dir) === dir && optional) return null;
    if (path.dirname(dir) === dir) throw new Error(`dependency not found: ${name}`);
  }
}

function edit(pkg, file, applied, from, to) {
  const target = path.join(findPackage(pkg), file);
  const text = readFileSync(target, 'utf8');
  if (text.includes(applied)) return;
  if (!text.includes(from)) throw new Error(`cannot patch ${pkg}/${file}: unexpected content`);
  writeFileSync(target, text.replace(from, to));
}

/** Patches superdough, node-web-audio-api and @kabelsalat/web so they work headless. */
export function patchDependencies() {
  edit(
    'superdough',
    'dist/index.mjs',
    'try { e.start(e.context.currentTime + 5), e.stop(); } catch {}',
    'e.start(e.context.currentTime + 5), e.stop();',
    'try { e.start(e.context.currentTime + 5), e.stop(); } catch {}',
  );
  edit(
    'node-web-audio-api',
    'js/AudioWorkletGlobalScope.js',
    'pathToFileURL(moduleUrl).href',
    'await import(moduleUrl);',
    "await import(require('node:path').isAbsolute(moduleUrl) ? require('node:url').pathToFileURL(moduleUrl).href : moduleUrl);",
  );
  const kabelDir = findPackage('@kabelsalat/web', true);
  if (!kabelDir) return;
  const kabel = path.join(kabelDir, 'package.json');
  const manifest = JSON.parse(readFileSync(kabel, 'utf8'));
  if (!manifest.exports) {
    manifest.exports = {
      '.': { import: './dist/index.mjs', require: './dist/index.js', default: './dist/index.mjs' },
    };
    writeFileSync(kabel, JSON.stringify(manifest, null, 2));
  }
}
