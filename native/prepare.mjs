// prepare.mjs: opens a squeezed model or picture with the very code the page does it with, web/unpack.js, for the Windows player, which calls this once for each such file.
// node prepare.mjs from to glb|bct. bct: a picture as the graphics card takes it: 'BOBT', its name for the format in 16 letters, width, height, how many sizes, then for each size width, height,
// bytes in a row and bytes, then the bytes.
import { readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { resolve } from 'node:path';
const [from, to, kind] = process.argv.slice(2), require = createRequire(import.meta.url), url = pathToFileURL(resolve(from)).href, net = globalThis.fetch;
// what little of a browser unpack.js asks for
Object.assign(globalThis, { require, __dirname: fileURLToPath(new URL('../web/decoders', import.meta.url)), __filename: 'basis.js' });
globalThis.location = { href: url };
globalThis.fetch = async u => { u = String(u?.url ?? u); return u.startsWith('file:') ? new Response(readFileSync(fileURLToPath(u))) : net(u); };
globalThis.document = { baseURI: url, createElement: () => ({}), head: { append(s) { try { const m = require(fileURLToPath(s.src)); globalThis[/draco/.test(s.src) ? 'DracoDecoderModule' : 'MeshoptDecoder'] = m; s.onload(); } catch (e) { console.error(e); s.onerror(); } } } };
const { whole, ktx2 } = await import('../web/unpack.js'), b = readFileSync(from), bytes = b.buffer.slice(b.byteOffset, b.byteOffset + b.length);
if (kind === 'glb') writeFileSync(to, new Uint8Array(await whole(bytes, url)));
else {
  const p = await ktx2(new Uint8Array(bytes), f => f === 'texture-compression-bc'), levels = p.format === 'rgba8unorm' ? p.levels.slice(0, 1) : p.levels, head = Buffer.alloc(32 + 16 * levels.length, ' ');
  head.write('BOBT' + p.format, 0); [p.width, p.height, levels.length].forEach((n, i) => head.writeUInt32LE(n, 20 + i * 4)); levels.forEach((l, k) => [l.width, l.height, l.row, l.bytes.length].forEach((n, i) => head.writeUInt32LE(n, 32 + k * 16 + i * 4)));
  writeFileSync(to, Buffer.concat([head, ...levels.map(l => l.bytes)]));
}
process.exit(0);
