// font.js: makes any fonts the browser can draw into one file for `bob.Fonts.read`: how wide each letter is, which pairs stand closer, and one picture for all of them that says for
// every dot how far it is from the letter's edge, so that letters stay sharp at any size and all text is one draw. Every font comes plain, bold, slanted and both.
// Ask for it among `files` of play(): { font: 'system-ui' }, { font: ['Georgia', { name: 'Orbitron', url: 'orbitron.woff2' }] }, { font: 'serif', also: 'αβγ' } for letters beyond those
// of western Europe. icons: ['skull.png', { name: 'heart', url: 'heart.svg' }] adds pictures, for `<icon=heart>` in a text and for panes; the name is that of the file if none is given. A name may begin with a weight, '600 Inter'. styles: 1 makes only the plain one of each, which is four times as quick to make.
const EM = 48, SPREAD = 8, MIPS = 4, SIZE = 1024;
let made = 0;
export async function font({ font: names = 'system-ui', also = '', styles = 4, icons = [] }, base = '') {
  const letters = new Set(also.replace(/\s/g, '')); for (let c = 33; c < 127; c++) letters.add(String.fromCharCode(c)); for (let c = 161; c < 256; c++) letters.add(String.fromCharCode(c)); for (const c of '–—‘’“”„•…€™←↑→↓×✓✕★♥●■▲▼◆') letters.add(c); letters.delete('\u00ad');
  const list = [' ', ...letters].map(c => c.codePointAt(0)).sort((a, b) => a - b), faces = [], drawn = Promise.all(icons.map(one => icon(one, base)));
  for (const one of [names].flat()) {
    const { name, url } = typeof one === 'string' ? { name: one } : one, [, weight = 400, family] = /^(?:(\d{3})\s+)?(.+)$/.exec(name.trim());
    if (url) document.fonts.add(await new FontFace(family, `url(${JSON.stringify(new URL(base + url, location.href).href)})`, { weight: '100 900' }).load());
    for (let k = 0; k < 4; k++) faces.push(k < styles ? face(`${k & 2 ? 'italic ' : ''}${k & 1 ? Math.min(900, Math.max(700, +weight + 300)) : weight} ${EM * 2}px ${/^[\w-]+$/.test(family) ? family : JSON.stringify(family)}`, list) : null);
  }
  await distances(faces.flatMap(f => f?.all ?? []).filter(g => g.w));
  // the tallest first, in rows, sheet upon sheet
  let x = 0, y = 0, row = 0, sheet = 0; for (const g of faces.flatMap(f => f?.all ?? []).filter(g => g.w).sort((a, b) => b.h - a.h)) { if (x + g.w > SIZE) { x = 0; y += row; row = 0; } if (y + g.h > SIZE) { x = y = row = 0; sheet++; } Object.assign(g, { x, y, sheet }); x += g.w; row = Math.max(row, g.h); }
  const sheets = sheet + 1, pictures = [new Uint8Array(SIZE * SIZE * sheets)]; for (const f of faces) for (const g of f?.all ?? []) for (let r = 0; r < g.h; r++) pictures[0].set(g.dots.subarray(r * g.w, (r + 1) * g.w), (g.sheet * SIZE + g.y + r) * SIZE + g.x);
  for (let m = 1; m < MIPS; m++) { const a = pictures[m - 1], w = SIZE >> m, h = w * sheets, o = new Uint8Array(w * h); for (let r = 0; r < h; r++) for (let c = 0; c < w; c++) { const k = (r * w * 2 + c) * 2; o[r * w + c] = (a[k] + a[k + 1] + a[k + w * 2] + a[k + w * 2 + 1] + 2) >> 2; } pictures.push(o); }
  const signs = await drawn, sheet2 = icons.length ? icons_(signs) : { size: 1, sheets: 1, pictures: [new Uint8Array(4)] };
  // 16 numbers of head, the name, then for each face 4 numbers, its letters of 10, its pairs of 2; icons of 16; the pictures last
  const file = `font/${made++}`, start = 80 + faces.reduce((n, f) => n + 16 + (f ? f.all.length * 40 + f.pairs.length * 8 : 0), 0) + signs.length * 64, long = start + pictures.reduce((n, p) => n + p.length, 0), o = new ArrayBuffer(long + sheet2.pictures.reduce((n, p) => n + p.length, 0)), u = new Uint32Array(o, 0, start / 4), f32 = new Float32Array(o, 0, start / 4);
  u.set([0x46424f42, SIZE, MIPS, sheets, faces.length, start]); u.set([signs.length, sheet2.size, sheet2.sheets, sheet2.pictures.length, long], 7); f32[6] = SPREAD / EM; new Uint8Array(o).set(new TextEncoder().encode(file.padEnd(16)), 64); let at = 20;
  for (const f of faces) { f32.set([f?.up ?? 0, f?.down ?? 0], at); u.set([f?.all.length ?? 0, f?.pairs.length ?? 0], at + 2); at += 4; for (const g of f?.all ?? []) { u[at] = g.code; f32.set([g.wide, g.left, g.top, g.w / EM, g.h / EM, (g.x ?? 0) / SIZE + (g.sheet ?? 0), (g.y ?? 0) / SIZE, g.w / SIZE, g.h / SIZE], at + 1); at += 10; } for (const [k, v] of f?.pairs ?? []) { u[at++] = k; f32[at++] = v; } }
  for (const g of signs) { new Uint8Array(o).set(new TextEncoder().encode(g.name.slice(0, 32).padEnd(32)).subarray(0, 32), at * 4); f32.set([g.w / g.h, g.x / sheet2.size + g.sheet, g.y / sheet2.size, g.w / sheet2.size, g.h / sheet2.size, g.w, g.h], at + 8); at += 16; }
  let to = start; for (const p of [...pictures, ...sheet2.pictures]) { new Uint8Array(o).set(p, to); to += p.length; } return { file, bytes: o };
}
/// One picture, of any kind the browser can show; svg too.
async function icon(one, base) {
  const { name = one.split('/').pop().replace(/\.\w+$/, ''), url = one } = typeof one === 'string' ? {} : one, i = new Image(); i.crossOrigin = 'anonymous'; i.src = url.startsWith('data:') ? url : base + url; await i.decode().catch(() => { throw Error('cannot read the icon ' + name); });
  const wide = i.naturalWidth || 128, tall = i.naturalHeight || 128, k = Math.min(1, 512 / Math.max(wide, tall)), w = Math.max(1, Math.round(wide * k)), h = Math.max(1, Math.round(tall * k)), c = new OffscreenCanvas(w, h).getContext('2d'); c.drawImage(i, 0, 0, w, h); return { name, w, h, rgba: c.getImageData(0, 0, w, h).data };
}
/// Icons in rows on sheets, eight dots apart, so that smaller copies do not run together. Colours are times their cover, or their edges would darken.
function icons_(list) {
  const gap = 8, size = Math.max(...list.map(g => Math.max(g.w, g.h) + gap)) <= 256 && list.reduce((n, g) => n + (g.w + gap) * (g.h + gap), 0) < 180000 ? 512 : 1024; let x = 0, y = 0, row = 0, sheet = 0;
  for (const g of [...list].sort((a, b) => b.h - a.h)) { if (x + g.w + gap > size) { x = 0; y += row; row = 0; } if (y + g.h + gap > size) { x = y = row = 0; sheet++; } Object.assign(g, { x: x + gap / 2, y: y + gap / 2, sheet }); x += g.w + gap; row = Math.max(row, g.h + gap); }
  const sheets = sheet + 1, pictures = [new Uint8Array(size * size * 4 * sheets)]; for (const g of list) for (let r = 0; r < g.h; r++) for (let c = 0; c < g.w; c++) { const a = (r * g.w + c) * 4, b = ((g.sheet * size + g.y + r) * size + g.x + c) * 4, k = g.rgba[a + 3] / 255; for (let j = 0; j < 3; j++) pictures[0][b + j] = Math.round(g.rgba[a + j] * k); pictures[0][b + 3] = g.rgba[a + 3]; }
  for (let m = 1; m < 4; m++) { const a = pictures[m - 1], w = size >> m, h = w * sheets, o = new Uint8Array(w * h * 4); for (let r = 0; r < h; r++) for (let c = 0; c < w; c++) for (let j = 0; j < 4; j++) { const k = (r * w * 2 + c) * 8 + j; o[(r * w + c) * 4 + j] = (a[k] + a[k + 4] + a[k + w * 8] + a[k + w * 8 + 4] + 2) >> 2; } pictures.push(o); }
  return { size, sheets, pictures };
}
/// One face: its letters with their dots, and its pairs. Drawn twice as large as it is kept, so that corners stay corners.
function face(css, list) {
  const K = 2, big = EM * K, far = SPREAD * K, pad = far + K, c = new OffscreenCanvas(big * 3, big * 3).getContext('2d', { willReadFrequently: true }); c.font = css; c.textBaseline = 'alphabetic'; c.fillStyle = '#fff'; const line = c.measureText('Hg');
  const all = list.map(code => {
    const t = String.fromCodePoint(code), m = c.measureText(t), left = Math.floor((-m.actualBoundingBoxLeft - pad) / K) * K, top = Math.floor((-m.actualBoundingBoxAscent - pad) / K) * K, w = Math.min(big * 3, Math.ceil((m.actualBoundingBoxRight + pad - left) / K) * K), h = Math.min(big * 3, Math.ceil((m.actualBoundingBoxDescent + pad - top) / K) * K);
    if (code === 32 || m.actualBoundingBoxRight + m.actualBoundingBoxLeft <= 0) return { code, wide: m.width / big, left: 0, top: 0, w: 0, h: 0 };
    c.clearRect(0, 0, w, h); c.fillText(t, -left, -top); return { code, wide: m.width / big, left: left / big, top: top / big, w: w / K, h: h / K, dots: c.getImageData(0, 0, w, h).data, K, far };
  });
  const pairs = [], one = new Map(all.map(g => [g.code, g.wide])); for (let a = 33; a < 127; a++) for (let b = 33; b < 127; b++) { const k = c.measureText(String.fromCharCode(a, b)).width / big - one.get(a) - one.get(b); if (Math.abs(k) > 0.004) pairs.push([a << 16 | b, k]); }
  return { all, pairs, up: line.fontBoundingBoxAscent / big, down: line.fontBoundingBoxDescent / big };
}
/// Turns what was drawn into distances, on a few threads beside this one, or here if there can be none.
async function distances(list) {
  const n = Math.min(4, (navigator.hardwareConcurrency ?? 2) - 1), here = part => { for (const g of part) g.dots = away(g.dots, g.w * g.K, g.h * g.K, g.K, g.far); };
  if (n < 2) return here(list);
  const code = URL.createObjectURL(new Blob([`${away}\nonmessage = e => { const o = e.data.map(g => away(g.dots, g.w * g.K, g.h * g.K, g.K, g.far)); postMessage(o, o.map(d => d.buffer)); };`], { type: 'text/javascript' }));
  await Promise.all(Array.from({ length: n }, (_, k) => list.filter((_, i) => i % n === k)).map(part => new Promise((ok, no) => {
    const w = new Worker(code); w.onmessage = e => { e.data.forEach((d, i) => part[i].dots = d); w.terminate(); ok(); }; w.onerror = e => { e.preventDefault(); w.terminate(); no(e); }; w.postMessage(part.map(({ dots, w, h, K, far }) => ({ dots, w, h, K, far })));
  }).catch(() => here(part))));
  URL.revokeObjectURL(code);
}
/// How far each dot is from the edge of what was drawn, 255 inside to 0 outside, from a picture K times as large. Exact between dots by way of how much of an edge dot is covered.
function away(rgba, w, h, K, far) {
  const n = w * h, inside = new Float64Array(n), outside = new Float64Array(n); for (let i = 0; i < n; i++) { const a = rgba[i * 4 + 3] / 255; outside[i] = a === 1 ? 0 : a === 0 ? 1e20 : Math.max(0, 0.5 - a) ** 2; inside[i] = a === 0 ? 0 : a === 1 ? 1e20 : Math.max(0, a - 0.5) ** 2; }
  const long = Math.max(w, h), v = new Int32Array(long), z = new Float64Array(long + 1), g = new Float64Array(long);
  // the least of (x - q)² + value(q) along a line, by the lower rim of all those parabolas; columns, then rows
  const pass = (d, from, step, m) => { let k = 0; for (let q = 0; q < m; q++) g[q] = d[from + q * step]; v[0] = 0; z[0] = -1e20; z[1] = 1e20; for (let q = 1; q < m; q++) { let s; do { const r = v[k]; s = (g[q] - g[r] + q * q - r * r) / (q - r) / 2; } while (s <= z[k] && --k > -1); k++; v[k] = q; z[k] = s; z[k + 1] = 1e20; } k = 0; for (let q = 0; q < m; q++) { while (z[k + 1] < q) k++; const r = v[k]; d[from + q * step] = g[r] + (q - r) ** 2; } };
  for (const d of [inside, outside]) { for (let x = 0; x < w; x++) pass(d, x, w, h); for (let y = 0; y < h; y++) pass(d, y * w, 1, w); }
  const W = w / K, H = h / K, o = new Uint8Array(W * H); for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) { let s = 0; for (let b = 0; b < K; b++) for (let a = 0; a < K; a++) { const i = (y * K + b) * w + x * K + a; s += Math.sqrt(inside[i]) - Math.sqrt(outside[i]); } o[y * W + x] = Math.max(0, Math.min(255, Math.round(127.5 + s / (K * K) / far * 127.5))); }
  return o;
}
