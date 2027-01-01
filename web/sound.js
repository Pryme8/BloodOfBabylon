// sound.js: the browser's half of bob/sound.blood. The program runs a second time on the sound thread, where it mixes; pictures and sound never wait for each other.
// The program exports <app>_sound_new(rate), _sound_add(h, samples, n), _sound_make(h, i), _sound_tell(h, rows, n) and _sound_render(h, out, n).
import { patient } from './bob.js';
import { club, isClub } from './club.js';
const WORK = `registerProcessor('bob', class extends AudioWorkletProcessor {
  constructor(o) { super(); const { module, app } = o.processorOptions, x = this.x = new WebAssembly.Instance(module, {}).exports; x.__wasm_call_ctors?.(); this.app = app; this.h = x[app + '_sound_new'](sampleRate); this.out = x.blood_alloc(1024, 16) >>> 0; this.long = 0; this.room(65536);
    this.port.onmessage = ({ data }) => { if (data.make !== undefined) x[app + '_sound_make'](this.h, data.make); else if (data.add) x[app + '_sound_add'](this.h, this.give(data.add), data.add.length); else if (data.rows) x[app + '_sound_tell'](this.h, this.give(data.rows), data.rows.length); if (data.ready) { this.go = true; this.port.postMessage('ready'); } }; }
  room(n) { if (n > this.long) { this.long = n; this.at = this.x.blood_alloc(n * 4, 16) >>> 0; if (!this.at) throw Error('no room for sounds'); } }
  give(a) { this.room(a.length); new Float32Array(this.x.memory.buffer, this.at, a.length).set(a); return this.at; }
  process(_, [out]) { if (!this.go) return true; const n = out[0].length; this.x[this.app + '_sound_render'](this.h, this.out, n * 2); const m = this.x.memory.buffer; out[0].set(new Float32Array(m, this.out, n)); out[1]?.set(new Float32Array(m, this.out + n * 4, n)); return true; }
});`;
/// list: addresses of recordings, or null where the program makes the sound itself. Call it from a click: a browser stays silent until then.
export async function listen(wasmUrl, app, list, say) {
  const ctx = new AudioContext({ sampleRate: 48000 }); ctx.resume(); const u = URL.createObjectURL(new Blob([WORK], { type: 'text/javascript' })); await ctx.audioWorklet.addModule(u); URL.revokeObjectURL(u);
  const module = await WebAssembly.compileStreaming(fetch(wasmUrl)), node = new AudioWorkletNode(ctx, 'bob', { numberOfInputs: 0, outputChannelCount: [2], processorOptions: { module, app } }), volume = ctx.createGain(); node.onprocessorerror = e => { (window.gpuErrors ??= []).push('sound: ' + (e.message ?? 'stopped')); };
  let n = 0; const got = await Promise.all(list.map(async u => { const a = u && await one(ctx, u); say?.(++n / list.length); return a; }));
  got.forEach((a, i) => a ? node.port.postMessage({ add: a }, [a.buffer]) : node.port.postMessage({ make: i }));
  await new Promise(r => { node.port.onmessage = r; node.port.postMessage({ ready: 1 }); }); node.connect(volume).connect(ctx.destination);
  return { ctx, volume: volume.gain, node, tell: rows => node.port.postMessage({ rows }, [rows.buffer]) };
}
/// One recording as one channel, or one sound of a .club file, see club.js.
export async function one(ctx, url) { if (isClub(url)) return club(url, ctx.sampleRate); const r = await patient(url); if (!r.ok) throw Error(url + ' ' + r.status); const b = await ctx.decodeAudioData(await r.arrayBuffer()), o = b.getChannelData(0).slice(); for (let c = 1; c < b.numberOfChannels; c++) { const d = b.getChannelData(c); for (let i = 0; i < o.length; i++) o[i] += d[i]; } if (b.numberOfChannels > 1) for (let i = 0; i < o.length; i++) o[i] /= b.numberOfChannels; return o; }
