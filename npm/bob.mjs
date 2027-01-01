#!/usr/bin/env node
// npx blood-of-babylon my-game      a folder with the engine and a small whole game in it, ready to play
// and in that folder, as npm start, npm run build, npm test, npm run pack:
// node bob.mjs start [port] | build | test | pack
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { spawnSync } from 'node:child_process';
import { basename, dirname, extname, join, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { crc32, deflateRawSync } from 'node:zlib';

const here = dirname(fileURLToPath(import.meta.url)), game = 'starter';
const stop = why => { console.error(why); process.exit(1); };
const files = (dir, at = '') => readdirSync(join(dir, at), { withFileTypes: true }).flatMap(f => f.isDirectory() ? files(dir, at + f.name + '/') : [at + f.name]);

function begin(name) {
  const from = dirname(here), to = resolve(name), called = basename(to).toLowerCase().replace(/[^a-z0-9._-]+/g, '-').replace(/^[._-]+/, '') || 'my-game';
  if (existsSync(to) && (!statSync(to).isDirectory() || readdirSync(to).length)) stop(`${to} is there already, and not empty.`);
  mkdirSync(to, { recursive: true });
  for (const part of ['bob', 'web', game]) cpSync(join(from, part), join(to, part), { recursive: true });
  cpSync(join(here, 'bob.mjs'), join(to, 'bob.mjs'));
  cpSync(join(from, 'LICENSE'), join(to, 'bob', 'LICENSE'));
  // which Bloodbox this bob was made with: fetched from GitHub at the first build
  cpSync(join(from, 'package.lock'), join(to, 'package.lock'));
  writeFileSync(join(to, 'workspace.blood'), `Workspace { members: ["bob", "${game}"], toolchain: "0.0.27" }\n`);
  writeFileSync(join(to, '.gitignore'), 'build/\n*.wasm\n*.dll\n*.lib\nnode_modules/\n');
  writeFileSync(join(to, 'package.json'), JSON.stringify({ name: called, version: '0.1.0', private: true, type: 'module', scripts: { start: 'node bob.mjs start', build: 'node bob.mjs build', test: 'node bob.mjs test', pack: 'node bob.mjs pack' } }, null, 2) + '\n');
  console.log(`${to}

  cd ${/\s/.test(name) ? `"${name}"` : name}
  npm start          play it: the game is built already
  npm run build      after a change to ${game}/game.blood; needs Blood 0.0.27 and an LLVM wasm-ld
  npm run pack       build/${game}.zip, for a games site`);
}

function blood(...args) {
  const r = spawnSync('blood', args, { cwd: here, stdio: 'inherit' });
  if (r.error) stop('The Blood compiler, `blood`, is not on the path. This needs Blood 0.0.27.');
  if (r.status) process.exit(r.status ?? 1);
}
function build() {
  if (!process.env.BLOOD_WASM_LD) console.log('If the linker is not found: set BLOOD_WASM_LD to the path of an LLVM wasm-ld.');
  blood('build', game, '--release', '--target', 'wasm32-unknown-unknown', '--emit', 'cdylib', '-o', `${game}/${game}.wasm`);
}

// To this computer only, and the browser never keeps an old copy.
function start(port) {
  const kinds = { '.html': 'text/html', '.js': 'text/javascript', '.mjs': 'text/javascript', '.wasm': 'application/wasm', '.json': 'application/json', '.png': 'image/png', '.jpg': 'image/jpeg', '.svg': 'image/svg+xml' };
  createServer((q, a) => {
    let path;
    try { path = resolve(here, '.' + decodeURIComponent(new URL(q.url, 'http://x').pathname)); } catch { a.writeHead(400).end(); return; }
    if (path === resolve(here)) { a.writeHead(302, { Location: `/${game}/index.html` }).end(); return; }
    if (!path.startsWith(resolve(here) + sep) || !existsSync(path) || !statSync(path).isFile()) { a.writeHead(404).end(); return; }
    a.writeHead(200, { 'Content-Type': kinds[extname(path).toLowerCase()] ?? 'application/octet-stream', 'Cache-Control': 'no-store' }).end(readFileSync(path));
  }).on('error', e => stop(e.code === 'EADDRINUSE' ? `Port ${port} is taken. Another: npm start -- 9000` : e.message))
    .listen(port, '127.0.0.1', () => console.log(`http://localhost:${port}/${game}/index.html    Ctrl+C ends it`));
}

// What web/pack.py does, without Python.
function pack() {
  if (!existsSync(join(here, game, game + '.wasm'))) stop('Build it first: npm run build');
  const all = new Map(files(join(here, game)).filter(f => !/\.(blood|dll|lib)$/.test(f)).map(f => [f, join(here, game, f)]));
  for (const f of ['bob.js', 'game.js', 'sound.js', 'club.js', 'unpack.js', 'font.js']) all.set('web/' + f, join(here, 'web', f));
  // the decoders are large: only those that some file here needs
  const seen = [...all].filter(([to]) => /\.(glb|gltf|ktx2)$/i.test(to)).map(([, f]) => readFileSync(f));
  for (const [mark, names] of [['KHR_draco_mesh_compression', ['draco_decoder.js', 'draco_decoder.wasm']], ['_meshopt_compression', ['meshopt_decoder.js']], [Buffer.from('ab4b5458203230bb', 'hex'), ['basis.js', 'basis.wasm']], ['KHR_texture_basisu', ['basis.js', 'basis.wasm']]])
    if (seen.some(b => b.includes(mark))) for (const n of [...names, 'README.md']) all.set('web/decoders/' + n, join(here, 'web', 'decoders', n));
  const body = [], list = []; let at = 0;
  for (const [to, f] of [...all].sort(([a], [b]) => a < b ? -1 : 1)) {
    let b = readFileSync(f); if (to.endsWith('.html')) b = Buffer.from(b.toString().replaceAll('../web/', './web/'));
    const name = Buffer.from(to), z = deflateRawSync(b), h = Buffer.alloc(26);
    // version, flags (names in UTF-8), deflate, time, 1980-01-01, sums and sizes
    h.writeUInt16LE(20, 0); h.writeUInt16LE(0x800, 2); h.writeUInt16LE(8, 4); h.writeUInt16LE(0x21, 8); h.writeUInt32LE(crc32(b), 10); h.writeUInt32LE(z.length, 14); h.writeUInt32LE(b.length, 18); h.writeUInt16LE(name.length, 22);
    const tail = Buffer.alloc(14); tail.writeUInt32LE(at, 10);
    body.push(Buffer.from('504b0304', 'hex'), h, name, z); list.push(Buffer.from('504b01021400', 'hex'), h, tail, name); at += 30 + name.length + z.length;
  }
  const index = Buffer.concat(list), end = Buffer.alloc(22);
  end.writeUInt32LE(0x06054b50, 0); end.writeUInt16LE(all.size, 8); end.writeUInt16LE(all.size, 10); end.writeUInt32LE(index.length, 12); end.writeUInt32LE(at, 16);
  mkdirSync(join(here, 'build'), { recursive: true });
  const out = join(here, 'build', game + '.zip'); writeFileSync(out, Buffer.concat([...body, index, end]));
  console.log(out, Math.round(statSync(out).size / 1024), 'KB,', all.size, 'files');
}

const [what, more] = process.argv.slice(2), made = existsSync(join(here, 'workspace.blood'));
if (made && what === 'start') start(Number(more) || 8791);
else if (made && what === 'build') build();
else if (made && what === 'test') blood('test', game);
else if (made && what === 'pack') pack();
else if (!made && what && !what.startsWith('-')) begin(what);
else console.log(made ? 'node bob.mjs start [port] | build | test | pack' : 'npx blood-of-babylon my-game    makes a game in a new folder, my-game');
