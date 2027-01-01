// The browser half of Blood of Babylon: makes what Blood describes, then plays back the commands Blood writes each frame. It decides nothing.
// begin: the function that starts the program, if not `<app>_new`. files: names of files whose bytes it wants before its other arguments, each as one `[u8]`; { font: 'bold system-ui' } for a font, see font.js; { sky: 'dusk' } for the six pictures of a sky box, see sky.js. A list of names among them comes
// as one too: how many, where each begins and how long it is, then the files; see `bob.parcel`. `<app>_size(h, width, height)` is called on every change of
// size if the program has it, `<app>_again(h)` when the graphics card was lost and everything is to be sent once more; after that `again()` of what play returns, if the page set it, for
// pictures the page paints itself.
export async function play(canvas, wasmUrl, app, args, { data = 4e6, base = '', files: wanted = [], begin = app + '_new' } = {}) {
  const load = u => u.sky ? import('./sky.js').then(m => m.sky(u, base)).then(f => loadFile[base + f.file] = f.bytes) : u.font || u.icons ? import('./font.js').then(m => m.font(u, base)).then(f => loadFile[base + f.file] = f.bytes) : patient(base + u).then(r => { if (!r.ok) throw Error(u + ' ' + r.status); return r.arrayBuffer(); }).then(b => opened(b, base + u)), join = all => { const long = all.map(b => b.byteLength + 3 & ~3), o = new Uint8Array(4 + 8 * all.length + long.reduce((a, n) => a + n, 0)), v = new DataView(o.buffer); let at = 4 + 8 * all.length; v.setUint32(0, all.length, true); all.forEach((b, i) => { v.setUint32(4 + 8 * i, at, true); v.setUint32(8 + 8 * i, b.byteLength, true); o.set(new Uint8Array(b), at); at += long[i]; }); return o.buffer; };
  const loads = wanted.map(u => Array.isArray(u) ? Promise.all(u.map(load)).then(join) : load(u));
  const { instance } = await WebAssembly.instantiateStreaming(fetch(wasmUrl), {}), x = instance.exports, room = n => { const p = x.blood_alloc(n, 16) >>> 0; if (!p) throw Error('out of memory'); return p; };
  x.__wasm_call_ctors?.();
  const given = (await Promise.all(loads)).flatMap(b => { const p = room(Math.max(1, b.byteLength)); new Uint8Array(x.memory.buffer, p, b.byteLength).set(new Uint8Array(b)); return [p, b.byteLength]; });
  const h = x[begin](...given, ...args), words = 65536, cmdAt = room(words * 4), dataAt = room(data * 4);
  let live = await onCard();
  // the card can be taken away, by a new driver or a laptop going to sleep: the program still knows everything, so it is all made again and the game goes on. A program without `<app>_again` begins from the start
  const game = { x, h, paint: (name, source) => live.paint(name, source), get dev() { return live.dev; }, get stats() { return live.stats; }, memory: () => x.memory.buffer.byteLength, again: null, frame: t => game.lost ? live.stats : live.frame(t), lost: false };
  const watch = () => live.dev.lost.then(e => { if (e.reason !== 'destroyed') game.restart(); });
  game.restart = async () => {
    if (game.lost) return; game.lost = true; const was = live.dev; if (!x[app + '_again']) return location.reload();
    for (let k = 0; ; k++) try { x[app + '_again'](h); live = await onCard(); break; } catch (e) { if (k > 9) return location.reload(); console.warn('no graphics card yet: ' + e.message); await new Promise(r => setTimeout(r, 300 * (k + 1))); }
    was.destroy(); game.lost = false; watch(); game.again?.();
  };
  watch(); return game;
  /// Everything that is on the graphics card, and what plays the commands.
  async function onCard() {
  const adapter = await navigator.gpu?.requestAdapter({ powerPreference: 'high-performance' });
  if (!adapter) throw Error('This browser has no WebGPU.');
  const want = ['timestamp-query', 'texture-compression-bc', 'texture-compression-astc', 'texture-compression-etc2', 'rg11b10ufloat-renderable'].filter(f => adapter.features.has(f));
  const dev = await adapter.requestDevice({ requiredFeatures: want, requiredLimits: { maxStorageBufferBindingSize: adapter.limits.maxStorageBufferBindingSize, maxBufferSize: adapter.limits.maxBufferSize } });
  dev.addEventListener('uncapturederror', e => { console.error('GPU: ' + e.error.message); (window.gpuErrors ??= []).push(e.error.message); });
  const S = sceneText(x, room, h, app + '_start');
  const buffers = S.buffers.map(([size, use]) => dev.createBuffer({ size, usage: use.split('+').reduce((a, u) => a | GPUBufferUsage[u.toUpperCase()], GPUBufferUsage.COPY_DST) }));
  const shared = new Map(), files = await Promise.all(S.files.map(f => { const k = f.join(); if (!shared.has(k)) shared.set(k, loadFile(dev, base + f[0], ...f.slice(1))); return shared.get(k); }));   // materials that ask for the same pictures get the same copy
  const around = S.around && await loadAround(dev, base + S.around[0], ...S.around.slice(1));
  const glow = want.includes('rg11b10ufloat-renderable') ? 'rg11b10ufloat' : 'rgba16float'; for (const s of S.screens) s[0] = s[0] === 'rgba16float' ? glow : s[0] === 'with-alpha' ? 'rgba16float' : s[0];   // half the size where the card can draw to it
  const shaders = S.shaders.map(code => dev.createShaderModule({ code }));
  const ctx = canvas.getContext('webgpu'), format = navigator.gpu.getPreferredCanvasFormat(); 
  const four = o => ({ shaderLocation: o, offset: 0, format: 'float32x4' }), verts = [{ arrayStride: 32, attributes: [four(0), { ...four(1), offset: 16 }] }, { arrayStride: 48, stepMode: 'instance', attributes: [four(2), { ...four(3), offset: 16 }, { ...four(4), offset: 32 }] }];
  const depth = more => ({ format: 'depth32float', depthWriteEnabled: true, depthCompare: 'less', ...more });
  const light = S.corners ? [{ format: glow }, { format: glow }] : [{ format: glow }];
  const four_ = { multisample: { count: 4 } }, solid = { primitive: { cullMode: 'back', frontFace: 'cw' }, depthStencil: depth() }, extra = { arrayStride: 4, stepMode: 'instance', attributes: [{ shaderLocation: 5, offset: 0, format: 'float32' }] };
  const sided = k => ({ cullMode: S.sheer[k] & 1 ? 'none' : 'back', frontFace: 'cw' }), over = { srcFactor: 'one', dstFactor: 'one-minus-src-alpha' };   // S.sheer: 1 both sides, 2 glass, 4 cut, 8 with places in pictures, 16 with other shapes to take on, 32 with parts that move by themselves, 64 with eight bones a corner, 128 glass that bends and so hides like a solid thing
  const one = { srcFactor: 'one', dstFactor: 'one' }, fade = { srcFactor: 'zero', dstFactor: 'one-minus-src' }, plus = format => ({ format, blend: { color: one, alpha: one } }), strip = { primitive: { topology: 'triangle-strip' } };
  const bones = [{ arrayStride: 8, attributes: [{ shaderLocation: 6, offset: 0, format: 'uint8x4' }, { shaderLocation: 7, offset: 4, format: 'unorm8x4' }] }, { arrayStride: 16, stepMode: 'instance', attributes: [four(8)] }];
  // a shape with places in pictures brings them in slot 5, after its corners in the same buffer
  const wraps = { arrayStride: 16, attributes: [{ shaderLocation: 9, offset: 0, format: 'float32x2' }, { shaderLocation: 10, offset: 8, format: 'unorm8x4' }, { shaderLocation: 11, offset: 12, format: 'float16x2' }] }, pulls = { arrayStride: 4, attributes: [{ shaderLocation: 12, offset: 0, format: 'uint32' }] }, overs = { arrayStride: 16, stepMode: 'instance', attributes: [four(13)] };
  const eight = { arrayStride: 16, attributes: [...bones[0].attributes, { shaderLocation: 14, offset: 8, format: 'uint8x4' }, { shaderLocation: 15, offset: 12, format: 'unorm8x4' }] };
  const streams = (list, k) => { const bits = S.sheer[k]; if (bits < 8) return list; const o = [...list, null, null, null].slice(0, 5); if (bits & 64) o[3] = eight; o.push(bits & 8 ? wraps : null, bits & 16 ? pulls : null, bits & 32 ? overs : null); while (!o.at(-1)) o.pop(); return o; };
  const make = { bodies: m => ({ vertex: { module: m, buffers: [...verts, null, ...bones] }, ...solid }), shade: m => ({ vertex: { module: m, buffers: verts }, ...solid }), film: m => ({ vertex: { module: m }, fragment: { module: m, targets: [{ format }] } }),
    sky: m => ({ vertex: { module: m }, fragment: { module: m, targets: light }, depthStencil: { ...depth(), depthWriteEnabled: false, depthCompare: 'less-equal' }, ...four_ }),
    lit: (m, i) => ({ vertex: { module: m, buffers: streams(S.levelled[i - 3] === 2 ? [...verts, extra, ...bones] : S.levelled[i - 3] ? [...verts, extra] : verts, i - 3) }, fragment: { module: m, targets: S.sheer[i - 3] & 2 ? light.map(t => ({ ...t, blend: { color: over, alpha: over } })) : light }, primitive: sided(i - 3), depthStencil: depth((S.sheer[i - 3] & 130) === 2 ? { depthWriteEnabled: false } : {}), ...four_ }),
    holes: (m, i) => { const k = S.holes[i - S.roles.indexOf('holes')]; return { vertex: { module: m, buffers: streams(S.levelled[k] === 2 ? [...verts, null, ...bones] : verts, k) }, ...(S.sheer[k] & 4 ? { fragment: { module: m, targets: [] } } : {}), primitive: sided(k), depthStencil: depth() }; },
    marks: (m, i) => { const k = i - S.roles.indexOf('marks'), max = { srcFactor: 'one', dstFactor: 'one', operation: 'max' }; return { vertex: { module: m, buffers: streams(S.levelled[k] === 2 ? [...verts, null, ...bones] : verts, k) }, fragment: { module: m, targets: [{ format: 'rgba8unorm', blend: { color: max, alpha: max } }] }, primitive: sided(k) }; },
    corner: m => ({ vertex: { module: m }, fragment: { module: m, targets: [{ format: 'rg16float' }] } }), air: m => ({ vertex: { module: m }, fragment: { module: m, targets: [{ format: 'rgba16float' }, { format: 'rgba16float' }] } }), blend: m => ({ vertex: { module: m }, fragment: { module: m, targets: [{ format: 'rgba16float' }] } }), lamps: m => ({ vertex: { module: m }, fragment: { module: m, targets: [plus('rgba16float'), plus('rgba16float')] }, ...strip }), glow: m => ({ vertex: { module: m }, fragment: { module: m, targets: [{ format: glow }] } }), rise: m => ({ vertex: { module: m }, fragment: { module: m, targets: [plus(glow)] } }),
    grains: m => ({ vertex: { module: m }, fragment: { module: m, targets: light.map(t => ({ ...t, blend: { color: over, alpha: over } })) }, depthStencil: depth({ depthWriteEnabled: false }), ...four_ }),
    laid: m => ({ vertex: { module: m }, fragment: { module: m, targets: [{ format: 'rgba16float', blend: { color: over, alpha: { srcFactor: 'zero', dstFactor: 'one' } } }] } }), laid_add: m => ({ vertex: { module: m }, fragment: { module: m, targets: [{ format: 'rgba16float', blend: { color: one, alpha: { srcFactor: 'zero', dstFactor: 'one' } } }] }, ...strip }),
    print: m => ({ vertex: { module: m }, fragment: { module: m, targets: [{ format, blend: { color: over, alpha: over } }] } }),
    add: m => ({ vertex: { module: m }, fragment: { module: m, targets: [plus(glow), ...(S.corners ? [{ format: glow, writeMask: 0 }] : [])] }, ...strip, depthStencil: depth({ depthWriteEnabled: false }), ...four_ }), puff: m => ({ vertex: { module: m }, fragment: { module: m, targets: [plus('rgba16float'), { format: 'r8unorm', blend: { color: fade, alpha: fade } }, plus(glow)] }, ...strip }), cells: (m, i) => ({ vertex: { module: m, buffers: streams(verts, i - S.roles.indexOf('cells')) }, fragment: { module: m, targets: [{ format: 'r8unorm', writeMask: 0 }] } }) };
  const pipes = await Promise.all(shaders.map((module, i) => S.roles[i] === 'compute' ? dev.createComputePipelineAsync({ layout: 'auto', compute: { module } }) : dev.createRenderPipelineAsync({ layout: 'auto', ...make[S.roles[i]](module, i) })));
  const T3 = GPUTextureUsage, volumes = S.volumes.map(([w, h, d, format = 'rgba16float']) => dev.createTexture({ size: [w, h, d || 1], dimension: d ? '3d' : '2d', format, usage: T3.TEXTURE_BINDING | T3.STORAGE_BINDING | T3.COPY_DST | T3.COPY_SRC }));
  const samplers = { compare: dev.createSampler({ compare: 'less', magFilter: 'linear', minFilter: 'linear' }), smooth: dev.createSampler({ magFilter: 'linear', minFilter: 'linear', mipmapFilter: 'linear', addressModeU: 'repeat', addressModeV: 'repeat', maxAnisotropy: 8 }), ...Object.fromEntries([['wrap', 'repeat', 'clamp-to-edge'], ['tile', 'repeat', 'repeat'], ['edge', 'clamp-to-edge', 'clamp-to-edge'], ['mips', 'clamp-to-edge', 'clamp-to-edge', 'linear']].map(([k, a, b, m = 'nearest']) => [k, dev.createSampler({ magFilter: 'linear', minFilter: 'linear', mipmapFilter: m, addressModeU: a, addressModeV: b, addressModeW: a })])) };
  let screens = [], groups = [], W = 0, H = 0; const sides = new Map();
  const resize = () => {
    const w = canvas.width, hh = canvas.height; if (w === W && hh === H) return; W = w; H = hh; x[app + '_size']?.(h, W, H); screens.forEach((t, i) => S.screens[i][1] > 0 || t.destroy()); for (const q of sides.values()) q.own.forEach(t => t.destroy()); sides.clear();
    ({ screens, groups } = pictures(w, hh, (i, size) => size > 0 && screens[i]));
  };
  /// The pictures a frame of this size is drawn by way of, but for those there are already.
  const pictures = (w, hh, kept) => {
    // what does not follow the size of the picture stays, and what was drawn into it
    const screens = S.screens.map(([f, size, count, layers = 1, mips = 1], i) => kept(i, size) || dev.createTexture({ size: size > 0 ? [size, size, layers] : size < 0 ? [Math.ceil(w / 2 ** -size), Math.ceil(hh / 2 ** -size)] : [w, hh], format: f, mipLevelCount: mips, sampleCount: count, usage: GPUTextureUsage.RENDER_ATTACHMENT | (count > 1 && !((S.corners || S.air || S.effects || S.echo || S.marks) && f.startsWith('depth')) ? 0 : GPUTextureUsage.TEXTURE_BINDING) }));
    const groups = S.groups.map(([pipe, slot, list]) => list.length ? dev.createBindGroup({ layout: pipes[pipe].getBindGroupLayout(slot), entries: list.map(([kind, i, slot_, layer, level], k) => ({ binding: slot_ ?? k, resource: kind === 'buffer' ? { buffer: buffers[i] } : kind === 'screen' ? screens[i].createView() : kind === 'shadow' ? screens[i].createView({ dimension: '2d-array' }) : kind === 'level' ? screens[i].createView({ dimension: '2d', baseArrayLayer: layer, arrayLayerCount: 1, baseMipLevel: level, mipLevelCount: 1 }) : kind === 'around' ? around : kind === 'file' ? files[i] : kind === 'volume' ? volumes[i].createView() : samplers[kind] })) }) : null);
    return { screens, groups };
  };
  /// A view has its own of them, as large as its picture; the shadows and the picture of the frame before are those of the main camera.
  const aside = to => { let q = sides.get(to); if (!q) { const shared = (i, size) => (size > 0 || S.echo && !S.bends && i === S.echo) && screens[i], t = dev.createTexture({ size: [to.width, to.height], format, usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.TEXTURE_BINDING }), set = pictures(to.width, to.height, shared); sides.set(to, q = { ...set, view: t.createView(), own: [t, ...set.screens.filter((s, i) => s !== screens[i])] }); } return q; };
  const timing = want.includes('timestamp-query') && { set: dev.createQuerySet({ type: 'timestamp', count: 24 }), buf: dev.createBuffer({ size: 192, usage: GPUBufferUsage.QUERY_RESOLVE | GPUBufferUsage.COPY_SRC }), free: [] };
  const stats = { move: 0, blood: 0, play: 0, gpu: 0, shade: 0, main: 0, film: 0, drawn: 0, commands: 0 };
  /// Plays one list of commands into a picture. Returns the buffer the times will be in, for the main one.
  const playback = (count, target, main, { screens, groups }) => {
    const mem = x.memory.buffer, C = new Uint32Array(mem, cmdAt, count + 1), enc = dev.createCommandEncoder();
    let pass = null, ordered = false;
    for (let i = 0; i < count;) switch (C[i++]) {
      case 19: i++; break;
      case 1: dev.queue.writeBuffer(buffers[C[i]], C[i + 1], mem, dataAt + C[i + 2] * 4, C[i + 3] * 4); i += 4; break;
      case 2: { const p = C[i++], T = timing && { timestampWrites: { querySet: timing.set, ...(p < 9 ? { beginningOfPassWriteIndex: p === 8 ? 14 : p * 2 } : {}), ...(p !== 8 ? { endOfPassWriteIndex: p > 8 ? 15 : p * 2 + 1 } : {}) } };
        pass = enc.beginRenderPass(p === 1 ? { colorAttachments: [{ view: screens[1].createView(), resolveTarget: screens[3].createView(), clearValue: [0, 0, 0, 1], loadOp: 'clear', storeOp: S.bends ? 'store' : 'discard' }, ...(S.corners ? [{ view: screens[4].createView(), resolveTarget: screens[5].createView(), clearValue: [0, 0, 0, 1], loadOp: 'clear', storeOp: S.bends ? 'store' : 'discard' }] : [])], depthStencilAttachment: { view: screens[2].createView(), depthClearValue: 1, depthLoadOp: 'clear', depthStoreOp: S.corners || S.air || S.effects || S.echo || S.marks ? 'store' : 'discard' }, ...T }
          : p === 8 ? { colorAttachments: [0, 1].map(k => ({ view: screens[S.air + k].createView(), loadOp: 'clear', storeOp: 'store' })), ...T }
          : p > 8 ? { colorAttachments: [{ view: screens[S.air + p - 7].createView(), loadOp: 'clear', storeOp: 'store' }], ...T }
          : p === 4 ? { colorAttachments: [{ view: screens[S.wall].createView(), loadOp: 'clear', storeOp: 'discard' }], ...T }
          : p === 3 ? { colorAttachments: [{ view: screens[6].createView(), loadOp: 'clear', storeOp: 'store' }], ...T }
          : { colorAttachments: [{ view: target, loadOp: 'clear', storeOp: 'store' }], ...T }); break; }
      case 20: pass = enc.beginRenderPass({ colorAttachments: [{ view: screens[1].createView(), resolveTarget: screens[3].createView(), loadOp: 'load', storeOp: 'store' }, ...(S.corners ? [{ view: screens[4].createView(), resolveTarget: screens[5].createView(), loadOp: 'load', storeOp: 'store' }] : [])], depthStencilAttachment: { view: screens[2].createView(), depthLoadOp: 'load', depthStoreOp: 'store' } }); break;   // on where the main pass was left
      case 3: pass.setPipeline(pipes[C[i++]]); break;
      case 4: pass.setBindGroup(C[i], groups[C[i + 1]]); i += 2; break;
      case 5: pass.setVertexBuffer(C[i], buffers[C[i + 1]], C[i + 2]); i += 3; break;
      case 6: if (ordered) pass.drawIndexed(C[i], C[i + 1], 0, 0, C[i + 2]); else pass.draw(C[i], C[i + 1], 0, C[i + 2]); i += 3; break;
      case 8: pass.setIndexBuffer(buffers[C[i++]], 'uint32'); ordered = true; break;
      case 9: pass.draw(C[i++]); break;
      case 10: { const p = C[i++]; pass = enc.beginComputePass(timing && p !== 7 ? { timestampWrites: { querySet: timing.set, beginningOfPassWriteIndex: p * 2, ...(p < 7 ? { endOfPassWriteIndex: p * 2 + 1 } : {}) } } : {}); break; }
      case 11: pass.dispatchWorkgroups(C[i], C[i + 1], C[i + 2]); i += 3; break;
      case 12: enc.clearBuffer(buffers[C[i]], C[i + 1], C[i + 2]); i += 3; break;
      case 13: { const a = volumes[C[i]]; enc.copyTextureToTexture({ texture: a }, { texture: volumes[C[i + 1]], origin: [0, C[i + 2], 0] }, [a.width, a.height, a.depthOrArrayLayers]); i += 3; break; }
      case 14: { const layer = C[i++], ends = C[i++]; pass = enc.beginRenderPass({ colorAttachments: [], depthStencilAttachment: { view: screens[0].createView({ dimension: '2d', baseArrayLayer: layer, arrayLayerCount: 1 }), depthClearValue: 1, depthLoadOp: 'clear', depthStoreOp: 'store' },
        ...(timing && ends ? { timestampWrites: { querySet: timing.set, ...(ends & 1 ? { beginningOfPassWriteIndex: 0 } : {}), ...(ends & 2 ? { endOfPassWriteIndex: 1 } : {}) } } : {}) }); break; }
      case 15: pass.drawIndirect(buffers[C[i]], C[i + 1]); i += 2; break;
      case 16: { const a = C[i++], b = C[i++], n = C[i++], to = []; for (let k = 0; k < n; k++, i += 4) to.push({ view: screens[C[i]].createView({ dimension: '2d', baseArrayLayer: C[i + 1], arrayLayerCount: 1, baseMipLevel: C[i + 2], mipLevelCount: 1 }), loadOp: C[i + 3] === 2 ? 'load' : 'clear', clearValue: C[i + 3] ? [1, 1, 1, 1] : [0, 0, 0, 0], storeOp: 'store' });
        pass = enc.beginRenderPass({ colorAttachments: to, ...(timing && (a || b) ? { timestampWrites: { querySet: timing.set, ...(a ? { beginningOfPassWriteIndex: a - 1 } : {}), ...(b ? { endOfPassWriteIndex: b - 1 } : {}) } } : {}) }); break; }
      case 17: { const a = C[i++], b = C[i++]; pass = enc.beginRenderPass({ colorAttachments: [], depthStencilAttachment: { view: screens[a].createView({ dimension: '2d', baseArrayLayer: b, arrayLayerCount: 1 }), depthClearValue: 1, depthLoadOp: 'clear', depthStoreOp: 'store' } }); break; }
      case 18: pass.draw(C[i], C[i + 1], 0, C[i + 2]); i += 3; break;
      case 7: pass.end(); ordered = false; break;
      default: throw Error('bad command at ' + (i - 1));
    }
    let read = null;
    if (main && timing && (read = timing.free.pop() ?? (timing.made = (timing.made ?? 0) + 1, timing.made < 6 ? dev.createBuffer({ size: 192, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST }) : null))) { enc.resolveQuerySet(timing.set, 0, S.effects ? 24 : S.air ? 16 : S.volumes.length ? 14 : S.corners ? 8 : 6, timing.buf, 0); enc.copyBufferToBuffer(timing.buf, 0, read, 0, 192); }
    dev.queue.submit([enc.finish()]);
    return read;
  };
  const frame = t => {
    if (dev.films) films(dev);
    resize(); const z = performance.now(); x[app + '_move'](h, t); const a = performance.now(); let count; const ask = () => (count = x[app + '_frame'](h, t, W / H, cmdAt, words, dataAt, data)) && new Uint32Array(x.memory.buffer, cmdAt, 2);
    // pictures from other cameras come first, each a whole list of its own
    let c; while ((c = ask())[0] === 19) { const to = dev.live?.[base + S.views[c[1]]]; if (to) { const q = aside(to); playback(count, q.view, false, q); fit(dev, q.view, to); } }
    if (c[0] === 21) { game.restart(); return stats; }   // `Scene.renew`: what there is on the card no longer fits
    const b = performance.now(), read = playback(count, ctx.getCurrentTexture().createView(), true, { screens, groups });
    if (read) read.mapAsync(GPUMapMode.READ).then(() => { const q = new BigInt64Array(read.getMappedRange()); const ms = (a, b) => { const v = Number(q[b] - q[a]) / 1e6; return v >= 0 && v < 1e4 ? v : 0; }; stats.gpu = ms(0, 5); stats.shade = ms(0, 1); stats.main = ms(2, 3); stats.film = ms(4, 5); if (S.corners) stats.corner = ms(6, 7); if (S.volumes.length) { stats.cells = ms(8, 9); stats.bounce = ms(10, 11); stats.sky = ms(12, 13); } if (S.air) stats.air = ms(14, 15); if (S.effects) { stats.effects = ms(16, 17); stats.smoke = ms(18, 19); stats.glare = ms(20, 21); } read.unmap(); timing.free.push(read); });
    stats.move = a - z; stats.blood = b - a; stats.play = performance.now() - b; stats.drawn = new Uint32Array(x.memory.buffer, cmdAt, count + 1)[count]; stats.commands = count; return stats;
  };
  ctx.configure({ device: dev, format, alphaMode: 'opaque' }); resize();   // so late that the last picture stays as long as it can
  // `Picture.live`: the page draws it, from a canvas, an image or a film
  const paint = (name, source) => { const t = dev.live?.[base + name]; if (!t) throw Error('no picture called ' + name); dev.queue.copyExternalImageToTexture({ source }, { texture: t }, [Math.min(t.width, source.displayWidth ?? source.videoWidth ?? source.width), Math.min(t.height, source.displayHeight ?? source.videoHeight ?? source.height)]); };
  return { frame, stats, paint, dev };
  }
}
/// What a model file is to Blood: itself, or made plain first by unpack.js.
async function opened(b, url) {
  const head = b.byteLength > 28 ? new DataView(b).getUint32(0, true) : 0; if (head !== 0x46546c67 && !(new Uint8Array(b, 0, 1)[0] === 123 && /\.gltf($|[?#])/.test(url))) return b;
  if (head === 0x46546c67 && !/_compression"|"data:/.test(new TextDecoder().decode(new Uint8Array(b, 20, new DataView(b).getUint32(12, true))))) return b;
  const { whole } = await import('./unpack.js'); return loadFile[url] = await whole(b, url);   // its pictures are cut from what came of it
}
/// fetch, but a small server that is asked for a hundred files at once turns some away: ask again.
export async function patient(url) { for (let k = 0; ; k++) try { return await fetch(url); } catch (e) { if (k > 5) throw e; await new Promise(r => setTimeout(r, 150 * 2 ** k)); } }
/// What the scene is made of, as Blood writes it. `<app>_start` returns how long the text is even when it does not fit, so a longer one gets a second go with room enough.
export function sceneText(x, room, h, start, space = 4194304) {
  let at = room(space), n = x[start](h, at, space);
  if (n > space) { space = n; at = room(space); n = x[start](h, at, space); if (n > space) throw Error(`the scene's text grew from ${space} to ${n} bytes while it was read`); }
  const text = new TextDecoder().decode(new Uint8Array(x.memory.buffer, at, n));
  try { return JSON.parse(text); } catch (e) { throw Error(`the scene's text, ${n} bytes from ${start}, is broken: ${e.message}`); }
}
async function loadFile(dev, url, format, size, layers, mips, at) {
  if (format === 'video') return loadVideo(dev, url);
  if (format === 'live') { const t = blank(dev, size, layers); (dev.live ??= {})[url] = t; return t.createView({ dimension: '2d-array' }); }
  if (format.startsWith('plain')) { const t = dev.createTexture({ size: [1, 1, 1], format: format === 'plain' ? 'rgba8unorm' : 'rgba8unorm-srgb', usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST }); dev.queue.writeTexture({ texture: t }, Uint8Array.from(url.slice(-8).match(/../g), h => parseInt(h, 16)), {}, [1, 1, 1]); return t.createView({ dimension: '2d-array' }); }
  const all = new Uint8Array(await (loadFile[url] ??= patient(url).then(r => { if (!r.ok) throw Error(url + ' ' + r.status); return r.arrayBuffer(); })));
  if (format.startsWith('image')) return loadImage(dev, size ? all.subarray(at, at + size) : all, format.startsWith('image-srgb') ? 'rgba8unorm-srgb' : 'rgba8unorm', format.endsWith('-over'));
  const t = dev.createTexture({ size: [size, size, layers], mipLevelCount: mips, format, usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST });
  const bare = { r8unorm: 1, rgba8unorm: 4 }[format]; if (bare) { for (let m = 0; m < mips; m++) { const w = size >> m; dev.queue.writeTexture({ texture: t, mipLevel: m }, all, { offset: at, bytesPerRow: w * bare, rowsPerImage: w }, [w, w, layers]); at += w * w * bare * layers; } return t.createView({ dimension: '2d-array' }); }
  for (let m = 0; m < mips; m++) { const w = size >> m, row = w * 4; dev.queue.writeTexture({ texture: t, mipLevel: m }, all, { offset: at, bytesPerRow: row, rowsPerImage: w / 4 }, [w, w, layers]); at += row * (w / 4) * layers; }
  return t.createView({ dimension: '2d-array' });
}
const blank = (dev, w, h) => dev.createTexture({ size: [w, h, 1], format: 'rgba8unorm-srgb', viewFormats: ['rgba8unorm'], usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST | GPUTextureUsage.RENDER_ATTACHMENT });
/// A film, silent and over and over. Each of its pictures goes to the graphics card once, see `films`.
async function loadVideo(dev, url) {
  const v = Object.assign(document.createElement('video'), { muted: true, loop: true, playsInline: true, crossOrigin: 'anonymous', preload: 'auto', src: url });
  await new Promise((ok, no) => { v.onloadeddata = ok; v.onerror = () => no(Error('cannot play ' + url)); }); const start = () => v.play().catch(() => addEventListener('pointerdown', start, { once: true })); start();
  const t = blank(dev, v.videoWidth, v.videoHeight), film = { v, t, fresh: true }, next = () => { film.fresh = true; v.requestVideoFrameCallback?.(next); }; next(); (dev.films ??= []).push(film); return t.createView({ dimension: '2d-array' });
}
/// A picture of any size drawn into another, whose colours are for the eye in both.
function fit(dev, from, to) {
  const format = 'rgba8unorm', pipe = dev.fitted ??= (() => { const module = dev.createShaderModule({ code: `@group(0) @binding(0) var a: texture_2d<f32>; @group(0) @binding(1) var s: sampler;
    struct Out { @builtin(position) clip: vec4f, @location(0) uv: vec2f }
    @vertex fn vs(@builtin(vertex_index) i: u32) -> Out { let q = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.0; return Out(vec4f(q.x * 2.0 - 1.0, 1.0 - q.y * 2.0, 0.0, 1.0), q); }
    @fragment fn fs(i: Out) -> @location(0) vec4f { let p = vec2f(dpdx(i.uv.x), dpdy(i.uv.y)) * 0.25; return (textureSampleLevel(a, s, i.uv - p, 0.0) + textureSampleLevel(a, s, i.uv + p, 0.0) + textureSampleLevel(a, s, i.uv + vec2f(p.x, -p.y), 0.0) + textureSampleLevel(a, s, i.uv + vec2f(-p.x, p.y), 0.0)) * 0.25; }` });
    return dev.createRenderPipeline({ layout: 'auto', vertex: { module }, fragment: { module, targets: [{ format }] } }); })(), sampler = dev.fitSampler ??= dev.createSampler({ magFilter: 'linear', minFilter: 'linear' }), enc = dev.createCommandEncoder();
  const pass = enc.beginRenderPass({ colorAttachments: [{ view: to.createView({ format }), loadOp: 'clear', storeOp: 'store' }] }); pass.setPipeline(pipe); pass.setBindGroup(0, dev.createBindGroup({ layout: pipe.getBindGroupLayout(0), entries: [{ binding: 0, resource: from }, { binding: 1, resource: sampler }] })); pass.draw(3); pass.end(); dev.queue.submit([enc.finish()]);
}
function films(dev) { for (const f of dev.films) if (f.fresh || !f.v.requestVideoFrameCallback) { f.fresh = false; dev.queue.copyExternalImageToTexture({ source: f.v }, { texture: f.t }, [f.t.width, f.t.height]); } }
/// A picture the browser can read (PNG, JPEG, WebP, AVIF), with its smaller copies, each drawn from the one before.
async function loadImage(dev, bytes, format, over) {
  if (bytes[0] === 0xab && bytes[1] === 0x4b && bytes[5] === 0x32) return loadKtx2(dev, bytes, format.slice(10));
  const picture = await createImageBitmap(new Blob([bytes]), { colorSpaceConversion: 'none', premultiplyAlpha: 'none', imageOrientation: over ? 'flipY' : 'from-image' }), { width: w, height: h } = picture, mips = 1 + Math.floor(Math.log2(Math.max(w, h)));
  const t = dev.createTexture({ size: [w, h, 1], mipLevelCount: mips, format, usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST | GPUTextureUsage.RENDER_ATTACHMENT });
  dev.queue.copyExternalImageToTexture({ source: picture }, { texture: t }, [w, h]); picture.close(); return shrunk(dev, t, format, mips);
}
/// A picture that stays squeezed on the graphics card. srgb: '-srgb' or nothing.
async function loadKtx2(dev, bytes, srgb) {
  const { format: kind, levels, width: w, height: h } = await (await import('./unpack.js')).ktx2(bytes, f => dev.features.has(f)), format = kind + srgb, bare = kind === 'rgba8unorm', mips = bare ? 1 + Math.floor(Math.log2(Math.max(w, h))) : levels.length;
  const t = dev.createTexture({ size: [w, h, 1], mipLevelCount: mips, format, usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST | (bare ? GPUTextureUsage.RENDER_ATTACHMENT : 0) });
  (bare ? levels.slice(0, 1) : levels).forEach((l, mipLevel) => dev.queue.writeTexture({ texture: t, mipLevel }, l.bytes, { bytesPerRow: l.row }, [l.width, l.height]));
  return bare ? shrunk(dev, t, format, mips) : t.createView({ dimension: '2d-array' });
}
/// Makes a picture's smaller copies, each drawn from the one before.
async function shrunk(dev, t, format, mips) {
  const module = dev.shrink ??= dev.createShaderModule({ code: `@group(0) @binding(0) var larger: texture_2d<f32>; @group(0) @binding(1) var smooth_: sampler;
    struct Out { @builtin(position) clip: vec4f, @location(0) uv: vec2f }
    @vertex fn vs(@builtin(vertex_index) i: u32) -> Out { let q = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.0; return Out(vec4f(q.x * 2.0 - 1.0, 1.0 - q.y * 2.0, 0.0, 1.0), q); }
    @fragment fn fs(i: Out) -> @location(0) vec4f { return textureSampleLevel(larger, smooth_, i.uv, 0.0); }` });
  const pipe = await ((dev.shrinks ??= {})[format] ??= dev.createRenderPipelineAsync({ layout: 'auto', vertex: { module }, fragment: { module, targets: [{ format }] } })), sampler = dev.createSampler({ magFilter: 'linear', minFilter: 'linear' }), enc = dev.createCommandEncoder();
  for (let m = 1; m < mips; m++) {
    const one = k => t.createView({ dimension: '2d', baseMipLevel: k, mipLevelCount: 1 }), pass = enc.beginRenderPass({ colorAttachments: [{ view: one(m), loadOp: 'clear', storeOp: 'store' }] });
    pass.setPipeline(pipe); pass.setBindGroup(0, dev.createBindGroup({ layout: pipe.getBindGroupLayout(0), entries: [{ binding: 0, resource: one(m - 1) }, { binding: 1, resource: sampler }] })); pass.draw(3); pass.end();
  }
  dev.queue.submit([enc.finish()]); return t.createView({ dimension: '2d-array' });
}
/// The surroundings: six pictures a size, colours for the eye divided by their fourth number, made into one cube of numbers that may be brighter than white.
async function loadAround(dev, url, wide, mips, places) {
  const all = new Uint8Array(loadFile[url] ?? await patient(url).then(r => { if (!r.ok) throw Error(url + ' ' + r.status); return r.arrayBuffer(); }));
  if (!places.length) return blurAround(dev, all, wide, mips);
  const pictures = await Promise.all(places.map(([at, long]) => createImageBitmap(new Blob([all.subarray(at, at + long)]), { colorSpaceConversion: 'none', premultiplyAlpha: 'none' })));
  const cube = dev.createTexture({ size: [wide, wide, 6], mipLevelCount: mips, format: 'rgba16float', usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.RENDER_ATTACHMENT });
  const module = dev.createShaderModule({ code: `@group(0) @binding(0) var packed: texture_2d<f32>;
    @vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0); }
    @fragment fn fs(@builtin(position) p: vec4f) -> @location(0) vec4f { let q = vec2i(p.xy); let c = textureLoad(packed, vec2i(q.x, i32(textureDimensions(packed).y) - 1 - q.y), 0); return vec4f(pow(c.rgb, vec3f(2.2)) / max(c.a, 1.0 / 255.0), 1.0); }` });
  const pipe = await dev.createRenderPipelineAsync({ layout: 'auto', vertex: { module }, fragment: { module, targets: [{ format: 'rgba16float' }] } }), enc = dev.createCommandEncoder(), used = [];
  pictures.forEach((picture, k) => {
    const t = dev.createTexture({ size: [picture.width, picture.height], format: 'rgba8unorm', usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST | GPUTextureUsage.RENDER_ATTACHMENT }); used.push(t);
    dev.queue.copyExternalImageToTexture({ source: picture }, { texture: t }, [picture.width, picture.height]); picture.close();
    const pass = enc.beginRenderPass({ colorAttachments: [{ view: cube.createView({ dimension: '2d', baseArrayLayer: k % 6, arrayLayerCount: 1, baseMipLevel: k / 6 | 0, mipLevelCount: 1 }), loadOp: 'clear', storeOp: 'store' }] });
    pass.setPipeline(pipe); pass.setBindGroup(0, dev.createBindGroup({ layout: pipe.getBindGroupLayout(0), entries: [{ binding: 0, resource: t.createView() }] })); pass.draw(3); pass.end();
  });
  dev.queue.submit([enc.finish()]); used.forEach(t => t.destroy()); return cube.createView({ dimension: 'cube' });
}
/// The same cube out of an .hdr panorama. Each smaller size is what a rougher surface mirrors: rays spread as they leave such a surface (GGX), each reading
/// a copy of the panorama as coarse as rays are far apart, so sixty-four are enough and a small sun leaves no specks.
async function blurAround(dev, all, wide, mips) {
  let at = 0; while (all[at] !== 10 || all[at + 1] !== 10) at++;
  const end = all.indexOf(10, at + 2), [, h, w] = new TextDecoder().decode(all.subarray(at + 2, end)).match(/-Y\s+(\d+)\s+\+X\s+(\d+)/).map(Number), pixels = new Uint32Array(w * h), row = new Uint8Array(w * 4); at = end + 1;
  for (let y = 0; y < h; y++) {
    if (all[at] === 2 && all[at + 1] === 2 && all[at + 2] < 128) { at += 4; for (let c = 0; c < 4; c++) for (let x = 0; x < w;) { let n = all[at++]; if (n > 128) { const v = all[at++]; for (n -= 128; n--;) row[4 * x++ + c] = v; } else while (n--) row[4 * x++ + c] = all[at++]; } }
    else { row.set(all.subarray(at, at + w * 4)); at += w * 4; }
    // three bytes with a common exponent become three nine-bit numbers with one
    for (let x = 0, o = y * w; x < w; x++, o++) { const k = x * 4, e = row[k + 3] - 113; if (e > 31) pixels[o] = 0xffffffff; else if (e >= 0) pixels[o] = (row[k] << 1 | row[k + 1] << 10 | row[k + 2] << 19 | e << 27) >>> 0; else if (e > -8) pixels[o] = (row[k] << 1 >> -e | row[k + 1] << 1 >> -e << 9 | row[k + 2] << 1 >> -e << 18) >>> 0; }
  }
  const use = GPUTextureUsage, sizes = 1 + Math.floor(Math.log2(Math.max(w, h))), raw = dev.createTexture({ size: [w, h], format: 'rgb9e5ufloat', usage: use.TEXTURE_BINDING | use.COPY_DST });
  dev.queue.writeTexture({ texture: raw }, pixels, { bytesPerRow: w * 4 }, [w, h]);
  const flat = dev.createTexture({ size: [w, h], mipLevelCount: sizes, format: 'rgba16float', usage: use.TEXTURE_BINDING | use.RENDER_ATTACHMENT }), cube = dev.createTexture({ size: [wide, wide, 6], mipLevelCount: mips, format: 'rgba16float', usage: use.TEXTURE_BINDING | use.RENDER_ATTACHMENT });
  const module = dev.createShaderModule({ code: `@group(0) @binding(0) var from_: texture_2d<f32>; @group(0) @binding(1) var smooth_: sampler; @group(0) @binding(2) var<uniform> K: vec4f;
    struct Out { @builtin(position) clip: vec4f, @location(0) uv: vec2f }
    @vertex fn vs(@builtin(vertex_index) i: u32) -> Out { let q = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.0; return Out(vec4f(q.x * 2.0 - 1.0, 1.0 - q.y * 2.0, 0.0, 1.0), q); }
    @fragment fn half_(i: Out) -> @location(0) vec4f { return textureSampleLevel(from_, smooth_, i.uv, 0.0); }
    fn seen(d: vec3f, level: f32) -> vec3f { return textureSampleLevel(from_, smooth_, vec2f(atan2(d.x, d.z) / 6.2831853 + 0.5, acos(clamp(d.y, -1.0, 1.0)) / 3.1415927), level).rgb; }
    // K: the side of the cube, how rough squared, how many pixels of the panorama there are for each radian
    @fragment fn side(i: Out) -> @location(0) vec4f {
      let p = i.uv * 2.0 - 1.0; var n = vec3f(1.0, -p.y, -p.x); let f = i32(K.x);
      if (f == 1) { n = vec3f(-1.0, -p.y, p.x); } else if (f == 2) { n = vec3f(p.x, 1.0, p.y); } else if (f == 3) { n = vec3f(p.x, -1.0, -p.y); } else if (f == 4) { n = vec3f(p.x, -p.y, 1.0); } else if (f == 5) { n = vec3f(-p.x, -p.y, -1.0); }
      n = normalize(n); if (K.y == 0.0) { return vec4f(seen(n, K.w), 1.0); }
      let t = normalize(cross(select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(n.y) > 0.9), n)); let b = cross(n, t); let a2 = K.y * K.y; var sum = vec4f(0.0);
      for (var k = 0u; k < 64u; k++) {
        let u = (f32(k) + 0.5) / 64.0; let turn = 6.2831853 * f32(reverseBits(k)) * 2.3283064e-10; let c2 = (1.0 - u) / (1.0 + (a2 - 1.0) * u); let s = sqrt(1.0 - c2);
        let h = (t * cos(turn) + b * sin(turn)) * s + n * sqrt(c2); let l = reflect(-n, h); let cos_ = dot(n, l); if (cos_ <= 0.0) { continue; }
        // how likely this ray was tells how much of the ball it stands for
        let d = a2 / (3.1415927 * pow(c2 * (a2 - 1.0) + 1.0, 2.0)); let level = log2(max(K.z * sqrt(4.0 / (d * 64.0)), 1.0)); sum += vec4f(seen(l, level), 1.0) * cos_;
      }
      return vec4f(sum.rgb / sum.w, 1.0);
    }` });
  const make = entryPoint => dev.createRenderPipelineAsync({ layout: 'auto', vertex: { module }, fragment: { module, entryPoint, targets: [{ format: 'rgba16float' }] } }), [halve, side] = await Promise.all([make('half_'), make('side')]), enc = dev.createCommandEncoder(), sampler = dev.createSampler({ addressModeU: 'repeat', magFilter: 'linear', minFilter: 'linear', mipmapFilter: 'linear' }), used = [raw, flat];
  const draw = (pipe, to, from, numbers) => {
    const entries = [{ binding: 0, resource: from }, { binding: 1, resource: sampler }]; if (numbers) { const buffer = dev.createBuffer({ size: 16, usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST }); used.push(buffer); dev.queue.writeBuffer(buffer, 0, new Float32Array(numbers)); entries.push({ binding: 2, resource: { buffer } }); }
    const pass = enc.beginRenderPass({ colorAttachments: [{ view: to, loadOp: 'clear', storeOp: 'store' }] }); pass.setPipeline(pipe); pass.setBindGroup(0, dev.createBindGroup({ layout: pipe.getBindGroupLayout(0), entries })); pass.draw(3); pass.end();
  };
  const one = (t, m, layer = 0) => t.createView({ dimension: '2d', baseMipLevel: m, mipLevelCount: 1, baseArrayLayer: layer, arrayLayerCount: 1 });
  for (let m = 0; m < sizes; m++) draw(halve, one(flat, m), m ? one(flat, m - 1) : raw.createView());
  for (let m = 0; m < mips; m++) for (let f = 0; f < 6; f++) draw(side, one(cube, m, f), flat.createView(), [f, m ? Math.min(2 ** (m / 0.8) / wide, 1) : 0, w / (2 * Math.PI), Math.max(0, Math.log2(w / 4 / wide))]);
  dev.queue.submit([enc.finish()]); used.forEach(t => t.destroy()); return cube.createView({ dimension: 'cube' });
}
