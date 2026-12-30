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
  const buffers = S.buffers.map(([size, use]) => dev.createBuffer({ size, usage: use.split('+').reduce((a, u) => a | GPUBufferUsage[u.toUpperCase()], GPUBufferUsage.COPY_DST) }));
  const files = await Promise.all(S.files.map(([url, format, size, layers, mips, at]) => loadFile(dev, base + url, format, size, layers, mips, at)));
  const glow = want.includes('rg11b10ufloat-renderable') ? 'rg11b10ufloat' : 'rgba16float'; for (const s of S.screens) s[0] = s[0] === 'rgba16float' ? glow : s[0] === 'with-alpha' ? 'rgba16float' : s[0];   // half the size where the card can draw to it
  const shaders = S.shaders.map(code => dev.createShaderModule({ code }));
  const ctx = canvas.getContext('webgpu'), format = navigator.gpu.getPreferredCanvasFormat(); ctx.configure({ device: dev, format, alphaMode: 'opaque' });
  const four = o => ({ shaderLocation: o, offset: 0, format: 'float32x4' }), verts = [{ arrayStride: 32, attributes: [four(0), { ...four(1), offset: 16 }] }, { arrayStride: 48, stepMode: 'instance', attributes: [four(2), { ...four(3), offset: 16 }, { ...four(4), offset: 32 }] }];
  const depth = more => ({ format: 'depth32float', depthWriteEnabled: true, depthCompare: 'less', ...more });
  const light = S.corners ? [{ format: glow }, { format: glow }] : [{ format: glow }];
  const four_ = { multisample: { count: 4 } }, solid = { primitive: { cullMode: 'back', frontFace: 'cw' }, depthStencil: depth() }, extra = { arrayStride: 4, stepMode: 'instance', attributes: [{ shaderLocation: 5, offset: 0, format: 'float32' }] };
  const make = { shade: m => ({ vertex: { module: m, buffers: verts }, ...solid }), film: m => ({ vertex: { module: m }, fragment: { module: m, targets: [{ format }] } }),
    sky: m => ({ vertex: { module: m }, fragment: { module: m, targets: light }, depthStencil: { ...depth(), depthWriteEnabled: false, depthCompare: 'less-equal' }, ...four_ }),
    lit: (m, i) => ({ vertex: { module: m, buffers: S.levelled[i - 3] ? [...verts, extra] : verts }, fragment: { module: m, targets: light }, ...solid, ...four_ }),
    corner: m => ({ vertex: { module: m }, fragment: { module: m, targets: [{ format: 'rg16float' }] } }), air: m => ({ vertex: { module: m }, fragment: { module: m, targets: [{ format: 'rgba16float' }, { format: 'rgba16float' }] } }), blend: m => ({ vertex: { module: m }, fragment: { module: m, targets: [{ format: 'rgba16float' }] } }), cells: m => ({ vertex: { module: m, buffers: verts }, fragment: { module: m, targets: [{ format: 'r8unorm', writeMask: 0 }] } }) };
  const pipes = await Promise.all(shaders.map((module, i) => S.roles[i] === 'compute' ? dev.createComputePipelineAsync({ layout: 'auto', compute: { module } }) : dev.createRenderPipelineAsync({ layout: 'auto', ...make[S.roles[i]](module, i) })));
  const T3 = GPUTextureUsage, volumes = S.volumes.map(([w, h, d, format = 'rgba16float']) => dev.createTexture({ size: [w, h, d || 1], dimension: d ? '3d' : '2d', format, usage: T3.TEXTURE_BINDING | T3.STORAGE_BINDING | T3.COPY_DST | T3.COPY_SRC }));
  const samplers = { compare: dev.createSampler({ compare: 'less', magFilter: 'linear', minFilter: 'linear' }), smooth: dev.createSampler({ magFilter: 'linear', minFilter: 'linear', mipmapFilter: 'linear', addressModeU: 'repeat', addressModeV: 'repeat', maxAnisotropy: 8 }), ...Object.fromEntries([['wrap', 'repeat', 'clamp-to-edge'], ['tile', 'repeat', 'repeat'], ['edge', 'clamp-to-edge', 'clamp-to-edge']].map(([k, a, b]) => [k, dev.createSampler({ magFilter: 'linear', minFilter: 'linear', addressModeU: a, addressModeV: b, addressModeW: a })])) };
  let screens = [], groups = [], W = 0, H = 0;
  const resize = () => {
    const w = canvas.width, hh = canvas.height; if (w === W && hh === H) return; W = w; H = hh; x[app + '_size']?.(h, W, H); screens.forEach(t => t.destroy());
    screens = S.screens.map(([f, size, count, layers = 1]) => dev.createTexture({ size: size > 0 ? [size, size, layers] : size < 0 ? [Math.ceil(w / 2), Math.ceil(hh / 2)] : [w, hh], format: f, sampleCount: count, usage: GPUTextureUsage.RENDER_ATTACHMENT | (count > 1 && !((S.corners || S.air) && f.startsWith('depth')) ? 0 : GPUTextureUsage.TEXTURE_BINDING) }));
    groups = S.groups.map(([pipe, slot, list]) => list.length ? dev.createBindGroup({ layout: pipes[pipe].getBindGroupLayout(slot), entries: list.map(([kind, i, slot_], k) => ({ binding: slot_ ?? k, resource: kind === 'buffer' ? { buffer: buffers[i] } : kind === 'screen' ? screens[i].createView() : kind === 'shadow' ? screens[i].createView({ dimension: '2d-array' }) : kind === 'file' ? files[i] : kind === 'volume' ? volumes[i].createView() : samplers[kind] })) }) : null);
  };
  const timing = want.includes('timestamp-query') && { set: dev.createQuerySet({ type: 'timestamp', count: 16 }), buf: dev.createBuffer({ size: 128, usage: GPUBufferUsage.QUERY_RESOLVE | GPUBufferUsage.COPY_SRC }), free: [] };
  const stats = { move: 0, blood: 0, play: 0, gpu: 0, shade: 0, main: 0, film: 0, drawn: 0, commands: 0 };
  const frame = t => {
    resize(); const z = performance.now(); x[app + '_move'](h, t); const a = performance.now(), count = x[app + '_frame'](h, t, W / H, cmdAt, words, dataAt, data), b = performance.now(), mem = x.memory.buffer, C = new Uint32Array(mem, cmdAt, count + 1), enc = dev.createCommandEncoder();
    let pass = null, ordered = false;
    for (let i = 0; i < count;) switch (C[i++]) {
      case 1: dev.queue.writeBuffer(buffers[C[i]], C[i + 1], mem, dataAt + C[i + 2] * 4, C[i + 3] * 4); i += 4; break;
      case 2: { const p = C[i++], T = timing && { timestampWrites: { querySet: timing.set, ...(p < 9 ? { beginningOfPassWriteIndex: p === 8 ? 14 : p * 2 } : {}), ...(p !== 8 ? { endOfPassWriteIndex: p > 8 ? 15 : p * 2 + 1 } : {}) } };
        pass = enc.beginRenderPass(p === 1 ? { colorAttachments: [{ view: screens[1].createView(), resolveTarget: screens[3].createView(), clearValue: [0, 0, 0, 1], loadOp: 'clear', storeOp: 'discard' }, ...(S.corners ? [{ view: screens[4].createView(), resolveTarget: screens[5].createView(), clearValue: [0, 0, 0, 1], loadOp: 'clear', storeOp: 'discard' }] : [])], depthStencilAttachment: { view: screens[2].createView(), depthClearValue: 1, depthLoadOp: 'clear', depthStoreOp: S.corners || S.air ? 'store' : 'discard' }, ...T }
          : p === 8 ? { colorAttachments: [0, 1].map(k => ({ view: screens[S.air + k].createView(), loadOp: 'clear', storeOp: 'store' })), ...T }
          : p > 8 ? { colorAttachments: [{ view: screens[S.air + p - 7].createView(), loadOp: 'clear', storeOp: 'store' }], ...T }
          : p === 4 ? { colorAttachments: [{ view: screens[S.wall].createView(), loadOp: 'clear', storeOp: 'discard' }], ...T }
          : p === 3 ? { colorAttachments: [{ view: screens[6].createView(), loadOp: 'clear', storeOp: 'store' }], ...T }
          : { colorAttachments: [{ view: ctx.getCurrentTexture().createView(), loadOp: 'clear', storeOp: 'store' }], ...T }); break; }
      case 3: pass.setPipeline(pipes[C[i++]]); break;
      case 4: pass.setBindGroup(C[i], groups[C[i + 1]]); i += 2; break;
      case 5: pass.setVertexBuffer(C[i], buffers[C[i + 1]], C[i + 2]); i += 3; break;
      case 6: if (ordered) pass.drawIndexed(C[i], C[i + 1], 0, 0, C[i + 2]); else pass.draw(C[i], C[i + 1], 0, C[i + 2]); i += 3; break;
      case 8: pass.setIndexBuffer(buffers[C[i++]], 'uint32'); ordered = true; break;
      case 9: pass.draw(C[i++]); break;
      case 10: { const p = C[i++]; pass = enc.beginComputePass(timing && p < 7 ? { timestampWrites: { querySet: timing.set, beginningOfPassWriteIndex: p * 2, endOfPassWriteIndex: p * 2 + 1 } } : {}); break; }
      case 11: pass.dispatchWorkgroups(C[i], C[i + 1], C[i + 2]); i += 3; break;
      case 12: enc.clearBuffer(buffers[C[i]], C[i + 1], C[i + 2]); i += 3; break;
      case 13: { const a = volumes[C[i]]; enc.copyTextureToTexture({ texture: a }, { texture: volumes[C[i + 1]], origin: [0, C[i + 2], 0] }, [a.width, a.height, a.depthOrArrayLayers]); i += 3; break; }
      case 14: { const layer = C[i++], ends = C[i++]; pass = enc.beginRenderPass({ colorAttachments: [], depthStencilAttachment: { view: screens[0].createView({ dimension: '2d', baseArrayLayer: layer, arrayLayerCount: 1 }), depthClearValue: 1, depthLoadOp: 'clear', depthStoreOp: 'store' },
        ...(timing && ends ? { timestampWrites: { querySet: timing.set, ...(ends & 1 ? { beginningOfPassWriteIndex: 0 } : {}), ...(ends & 2 ? { endOfPassWriteIndex: 1 } : {}) } } : {}) }); break; }
      case 7: pass.end(); ordered = false; break;
      default: throw Error('bad command at ' + (i - 1));
    }
    let read = null;
    if (timing && (read = timing.free.pop() ?? (timing.made = (timing.made ?? 0) + 1, timing.made < 6 ? dev.createBuffer({ size: 128, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST }) : null))) { enc.resolveQuerySet(timing.set, 0, S.air ? 16 : S.volumes.length ? 14 : S.corners ? 8 : 6, timing.buf, 0); enc.copyBufferToBuffer(timing.buf, 0, read, 0, 128); }
    dev.queue.submit([enc.finish()]);
    if (read) read.mapAsync(GPUMapMode.READ).then(() => { const q = new BigInt64Array(read.getMappedRange()); const ms = (a, b) => Number(q[b] - q[a]) / 1e6; stats.gpu = ms(0, 5); stats.shade = ms(0, 1); stats.main = ms(2, 3); stats.film = ms(4, 5); if (S.corners) stats.corner = ms(6, 7); if (S.volumes.length) { stats.cells = ms(8, 9); stats.bounce = ms(10, 11); stats.sky = ms(12, 13); } if (S.air) stats.air = ms(14, 15); read.unmap(); timing.free.push(read); });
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
