// club.js: sounds that are made where they are played. A .club file holds the knobs and notes of a bank of synthesised sounds in a few KB; `sounds/machines.club#low-braam`
// names one of them, wherever a recording's address may stand. After the name: `:-5` or `:+7` semitones, `:v2` another take, `:left` or `:right` one ear of it.
// club.wasm, which makes them, lies beside the file. They are made once, on several threads, and kept in the browser's cache.
const WORK = `let x, h; const put = b => { const p = x.club_alloc(b.length) >>> 0; new Uint8Array(x.memory.buffer, p, b.length).set(b); return p; };
onmessage = ({ data: d }) => {
  if (d.module) { x = new WebAssembly.Instance(d.module, {}).exports; const p = put(d.pack); h = x.club_open(p, d.pack.length) >>> 0; x.club_free(p, d.pack.length); return; }
  try { const s = new TextEncoder().encode(d.spec), p = put(s), n = x.club_alloc(4) >>> 0, a = h && x.club_bake(h, p, s.length, d.rate, n) >>> 0;
    if (!a) { const w = x.club_alloc(300) >>> 0; throw Error(new TextDecoder().decode(new Uint8Array(x.memory.buffer, w, x.club_why(w, 300)).slice())); }
    const long = new Uint32Array(x.memory.buffer, n, 1)[0], o = new Float32Array(x.memory.buffer, a, long).slice(); x.club_free_samples(a, long); x.club_free(p, s.length); x.club_free(n, 4);
    postMessage({ i: d.i, o }, [o.buffer]); } catch (e) { postMessage({ i: d.i, why: e.message }); }
};`;
const packs = new Map(), begun = new Map();
const got = async url => { const r = await fetch(url); if (!r.ok) throw Error(url + ' ' + r.status); return new Uint8Array(await r.arrayBuffer()); };
const named = async b => [...new Uint8Array(await crypto.subtle.digest('SHA-256', b))].slice(0, 12).map(v => v.toString(16).padStart(2, '0')).join('');

/// The file, its cache and its threads, once for each file.
function open(file) {
  if (!packs.has(file)) packs.set(file, (async () => {
    const wasm = new URL('club.wasm', file).href, [pack, code] = await Promise.all([got(file), got(wasm)]);
    // a page that is not served safely has no cache: then they are made at every start
    let kept = null, home = '';
    try { kept = await caches.open('club'); const mine = new URL('club-cache/' + await named(new TextEncoder().encode(file)) + '/', location.origin + '/').href; home = mine + await named(new Uint8Array([...pack, ...new Uint8Array(await crypto.subtle.digest('SHA-256', code))])) + '/';
      for (const k of await kept.keys()) if (k.url.startsWith(mine) && !k.url.startsWith(home)) kept.delete(k); } catch { kept = null; }
    return { pack, code, kept, home, queue: [], waiting: new Map(), threads: 0, n: 0 };
  })().catch(e => { packs.delete(file); throw e; }));
  return packs.get(file);
}
function thread(p) {
  p.threads++; const u = URL.createObjectURL(new Blob([WORK], { type: 'text/javascript' })), w = new Worker(u); let now;
  const next = () => { now = p.queue.shift(); if (now) w.postMessage(now); else { w.terminate(); URL.revokeObjectURL(u); p.threads--; } };
  const done = (i, f) => { const q = p.waiting.get(i); p.waiting.delete(i); if (q) f(q); };
  w.onmessage = ({ data: d }) => { done(d.i, q => d.o ? q.yes(d.o) : q.no(Error(d.why))); next(); };
  w.onerror = e => { e.preventDefault?.(); if (now) done(now.i, q => q.no(Error(e.message || 'the synth stopped'))); w.terminate(); URL.revokeObjectURL(u); p.threads--; if (p.queue.length) thread(p); };
  w.postMessage({ module: p.module, pack: p.pack }); next();
}
async function make(address, rate) {
  const at = address.lastIndexOf('#'), spec = address.slice(at + 1), p = await open(new URL(address.slice(0, at), document.baseURI).href), key = p.home + encodeURIComponent(spec) + '-' + rate;
  const old = p.kept && await p.kept.match(key).catch(() => null);
  if (old) { const s = new Int16Array(await old.arrayBuffer()), o = new Float32Array(s.length); for (let i = 0; i < o.length; i++) o[i] = s[i] / 32767; return o; }
  p.module = await (p.compiling ??= WebAssembly.compile(p.code));
  const o = await new Promise((yes, no) => { const i = p.n++; p.waiting.set(i, { yes, no }); p.queue.push({ i, spec, rate }); if (p.threads < Math.min(16, Math.max(1, (navigator.hardwareConcurrency || 4) - 2))) thread(p); });
  if (p.kept) { const s = new Int16Array(o.length); for (let i = 0; i < s.length; i++) s[i] = Math.round(Math.max(-1, Math.min(1, o[i])) * 32767); p.kept.put(key, new Response(s.buffer)).catch(() => {}); }
  return o;
}
export const isClub = url => typeof url === 'string' && url.includes('.club#');
/// Begins to make all of a list that are of this kind, before anybody asks for them: it needs no click, as hearing them does.
export function ready(list, rate = 48000) { for (const u of list) if (isClub(u) && !begun.has(u + '@' + rate)) { const m = make(u, rate); m.catch(() => {}); begun.set(u + '@' + rate, m); } }
/// One of them as one channel. Whoever asks owns it.
export function club(url, rate = 48000) { const k = url + '@' + rate, m = begun.get(k) ?? make(url, rate); begun.delete(k); return m; }
