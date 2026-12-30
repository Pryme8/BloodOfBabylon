// The browser half of Blood of Babylon: makes what Blood describes, then plays back the commands Blood writes each frame. It decides nothing.
// files: names of files whose bytes `<app>_new` wants before its other arguments, each as one `[u8]`. `<app>_size(h, width, height)` is called on every change of
// size if the program has it.
export async function play(canvas, wasmUrl, app, args, { data = 4e6, base = '', files: wanted = [] } = {}) {
  const adapter = await navigator.gpu?.requestAdapter({ powerPreference: 'high-performance' });
  if (!adapter) throw Error('This browser has no WebGPU.');
  const want = ['timestamp-query', 'texture-compression-bc', 'rg11b10ufloat-renderable'].filter(f => adapter.features.has(f));
  const dev = await adapter.requestDevice({ requiredFeatures: want, requiredLimits: { maxStorageBufferBindingSize: adapter.limits.maxStorageBufferBindingSize, maxBufferSize: adapter.limits.maxBufferSize } });
  dev.addEventListener('uncapturederror', e => { console.error('GPU: ' + e.error.message); (window.gpuErrors ??= []).push(e.error.message); });
  const loads = wanted.map(u => fetch(base + u).then(r => { if (!r.ok) throw Error(u + ' ' + r.status); return r.arrayBuffer(); }));
  const { instance } = await WebAssembly.instantiateStreaming(fetch(wasmUrl), {}), x = instance.exports, room = n => { const p = x.blood_alloc(n, 16) >>> 0; if (!p) throw Error('out of memory'); return p; };
  x.__wasm_call_ctors?.();
  const given = (await Promise.all(loads)).flatMap(b => { const p = room(Math.max(1, b.byteLength)); new Uint8Array(x.memory.buffer, p, b.byteLength).set(new Uint8Array(b)); return [p, b.byteLength]; });
  const h = x[app + '_new'](...given, ...args), textAt = room(262144), n = x[app + '_start'](h, textAt, 262144), S = JSON.parse(new TextDecoder().decode(new Uint8Array(x.memory.buffer, textAt, n)));
  const words = 65536, cmdAt = room(words * 4), dataAt = room(data * 4);
  const buffers = S.buffers.map(([size, use]) => dev.createBuffer({ size, usage: GPUBufferUsage[use.toUpperCase()] | GPUBufferUsage.COPY_DST }));
  const files = await Promise.all(S.files.map(([url, format, size, layers, mips, at]) => loadFile(dev, base + url, format, size, layers, mips, at)));
  const glow = want.includes('rg11b10ufloat-renderable') ? 'rg11b10ufloat' : 'rgba16float'; for (const s of S.screens) if (s[0] === 'rgba16float') s[0] = glow;   // half the size where the card can draw to it
  const shaders = S.shaders.map(code => dev.createShaderModule({ code }));
  const ctx = canvas.getContext('webgpu'), format = navigator.gpu.getPreferredCanvasFormat(); ctx.configure({ device: dev, format, alphaMode: 'opaque' });
  const four = o => ({ shaderLocation: o, offset: 0, format: 'float32x4' }), verts = [{ arrayStride: 32, attributes: [four(0), { ...four(1), offset: 16 }] }, { arrayStride: 48, stepMode: 'instance', attributes: [four(2), { ...four(3), offset: 16 }, { ...four(4), offset: 32 }] }];
  const depth = more => ({ format: 'depth32float', depthWriteEnabled: true, depthCompare: 'less', ...more });
  const light = S.corners ? [{ format: glow }, { format: glow }] : [{ format: glow }];
  const pipes = await Promise.all(shaders.map((module, i) => dev.createRenderPipelineAsync(S.corners && i === shaders.length - 1 ? { layout: 'auto', vertex: { module }, fragment: { module, targets: [{ format: 'rg16float' }] } } : i === 1 ? { layout: 'auto', vertex: { module }, fragment: { module, targets: [{ format }] } }
    : i === 2 ? { layout: 'auto', vertex: { module }, fragment: { module, targets: light }, depthStencil: { ...depth(), depthWriteEnabled: false, depthCompare: 'less-equal' }, multisample: { count: 4 } }
    : i === 0 ? { layout: 'auto', vertex: { module, buffers: verts }, primitive: { cullMode: 'back', frontFace: 'cw' }, depthStencil: depth() }
    : { layout: 'auto', vertex: { module, buffers: S.levelled[i - 3] ? [...verts, { arrayStride: 4, stepMode: 'instance', attributes: [{ shaderLocation: 5, offset: 0, format: 'float32' }] }] : verts }, fragment: { module, targets: light }, primitive: { cullMode: 'back', frontFace: 'cw' }, depthStencil: depth(), multisample: { count: 4 } })));
  const samplers = { compare: dev.createSampler({ compare: 'less', magFilter: 'linear', minFilter: 'linear' }), smooth: dev.createSampler({ magFilter: 'linear', minFilter: 'linear', mipmapFilter: 'linear', addressModeU: 'repeat', addressModeV: 'repeat', maxAnisotropy: 8 }) };
  let screens = [], groups = [], W = 0, H = 0;
  const resize = () => {
    const w = canvas.width, hh = canvas.height; if (w === W && hh === H) return; W = w; H = hh; x[app + '_size']?.(h, W, H); screens.forEach(t => t.destroy());
    screens = S.screens.map(([f, size, count]) => dev.createTexture({ size: size > 0 ? [size, size] : size < 0 ? [Math.ceil(w / 2), Math.ceil(hh / 2)] : [w, hh], format: f, sampleCount: count, usage: GPUTextureUsage.RENDER_ATTACHMENT | (count > 1 && !(S.corners && f.startsWith('depth')) ? 0 : GPUTextureUsage.TEXTURE_BINDING) }));
    groups = S.groups.map(([pipe, slot, list]) => list.length ? dev.createBindGroup({ layout: pipes[pipe].getBindGroupLayout(slot), entries: list.map(([kind, i], binding) => ({ binding, resource: kind === 'buffer' ? { buffer: buffers[i] } : kind === 'screen' ? screens[i].createView() : kind === 'file' ? files[i] : samplers[kind] })) }) : null);
  };
  const timing = want.includes('timestamp-query') && { set: dev.createQuerySet({ type: 'timestamp', count: 8 }), buf: dev.createBuffer({ size: 64, usage: GPUBufferUsage.QUERY_RESOLVE | GPUBufferUsage.COPY_SRC }), free: [] };
  const stats = { move: 0, blood: 0, play: 0, gpu: 0, shade: 0, main: 0, film: 0, drawn: 0, commands: 0 };
  const frame = t => {
    resize(); const z = performance.now(); x[app + '_move'](h, t); const a = performance.now(), count = x[app + '_frame'](h, t, W / H, cmdAt, words, dataAt, data), b = performance.now(), mem = x.memory.buffer, C = new Uint32Array(mem, cmdAt, count + 1), enc = dev.createCommandEncoder();
    let pass = null, ordered = false;
    for (let i = 0; i < count;) switch (C[i++]) {
      case 1: dev.queue.writeBuffer(buffers[C[i]], C[i + 1], mem, dataAt + C[i + 2] * 4, C[i + 3] * 4); i += 4; break;
      case 2: { const p = C[i++], T = timing && { timestampWrites: { querySet: timing.set, beginningOfPassWriteIndex: p * 2, endOfPassWriteIndex: p * 2 + 1 } };
        pass = enc.beginRenderPass(p === 0 ? { colorAttachments: [], depthStencilAttachment: { view: screens[0].createView(), depthClearValue: 1, depthLoadOp: 'clear', depthStoreOp: 'store' }, ...T }
          : p === 1 ? { colorAttachments: [{ view: screens[1].createView(), resolveTarget: screens[3].createView(), clearValue: [0, 0, 0, 1], loadOp: 'clear', storeOp: 'discard' }, ...(S.corners ? [{ view: screens[4].createView(), resolveTarget: screens[5].createView(), clearValue: [0, 0, 0, 1], loadOp: 'clear', storeOp: 'discard' }] : [])], depthStencilAttachment: { view: screens[2].createView(), depthClearValue: 1, depthLoadOp: 'clear', depthStoreOp: S.corners ? 'store' : 'discard' }, ...T }
          : p === 3 ? { colorAttachments: [{ view: screens[6].createView(), loadOp: 'clear', storeOp: 'store' }], ...T }
          : { colorAttachments: [{ view: ctx.getCurrentTexture().createView(), loadOp: 'clear', storeOp: 'store' }], ...T }); break; }
      case 3: pass.setPipeline(pipes[C[i++]]); break;
      case 4: pass.setBindGroup(C[i], groups[C[i + 1]]); i += 2; break;
      case 5: pass.setVertexBuffer(C[i], buffers[C[i + 1]], C[i + 2]); i += 3; break;
      case 6: if (ordered) pass.drawIndexed(C[i], C[i + 1], 0, 0, C[i + 2]); else pass.draw(C[i], C[i + 1], 0, C[i + 2]); i += 3; break;
      case 8: pass.setIndexBuffer(buffers[C[i++]], 'uint32'); ordered = true; break;
      case 9: pass.draw(C[i++]); break;
      case 7: pass.end(); ordered = false; break;
      default: throw Error('bad command at ' + (i - 1));
    }
    let read = null;
    if (timing && (read = timing.free.pop() ?? (timing.made = (timing.made ?? 0) + 1, timing.made < 6 ? dev.createBuffer({ size: 64, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST }) : null))) { enc.resolveQuerySet(timing.set, 0, 8, timing.buf, 0); enc.copyBufferToBuffer(timing.buf, 0, read, 0, 64); }
    dev.queue.submit([enc.finish()]);
    if (read) read.mapAsync(GPUMapMode.READ).then(() => { const q = new BigInt64Array(read.getMappedRange()); const ms = (a, b) => Number(q[b] - q[a]) / 1e6; stats.gpu = ms(0, 5); stats.shade = ms(0, 1); stats.main = ms(2, 3); stats.film = ms(4, 5); if (S.corners) stats.corner = ms(6, 7); read.unmap(); timing.free.push(read); });
    stats.move = a - z; stats.blood = b - a; stats.play = performance.now() - b; stats.drawn = C[count]; stats.commands = count; return stats;
  };
  resize(); return { frame, stats, dev, x, h, memory: () => x.memory.buffer.byteLength };
}
async function loadFile(dev, url, format, size, layers, mips, at) {
  const all = new Uint8Array(await (loadFile[url] ??= fetch(url).then(r => { if (!r.ok) throw Error(url + ' ' + r.status); return r.arrayBuffer(); })));
  const t = dev.createTexture({ size: [size, size, layers], mipLevelCount: mips, format, usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST });
  for (let m = 0; m < mips; m++) { const w = size >> m, row = w * 4; dev.queue.writeTexture({ texture: t, mipLevel: m }, all, { offset: at, bytesPerRow: row, rowsPerImage: w / 4 }, [w, w, layers]); at += row * (w / 4) * layers; }
  return t.createView({ dimension: '2d-array' });
}
