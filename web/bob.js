// The browser half of Blood of Babylon: makes what Blood describes, then plays back the commands Blood writes each frame. It decides nothing.
// begin: the function that starts the program, if not `<app>_new`. files: names of files whose bytes it wants before its other arguments, each as one `[u8]`. A list of names among them comes
// as one too: how many, where each begins and how long it is, then the files; see `bob.parcel`. `<app>_size(h, width, height)` is called on every change of
// size if the program has it.
export async function play(canvas, wasmUrl, app, args, { data = 4e6, base = '', files: wanted = [], begin = app + '_new' } = {}) {
  const adapter = await navigator.gpu?.requestAdapter({ powerPreference: 'high-performance' });
  if (!adapter) throw Error('This browser has no WebGPU.');
  const want = ['timestamp-query', 'texture-compression-bc', 'rg11b10ufloat-renderable'].filter(f => adapter.features.has(f));
  const dev = await adapter.requestDevice({ requiredFeatures: want, requiredLimits: { maxStorageBufferBindingSize: adapter.limits.maxStorageBufferBindingSize, maxBufferSize: adapter.limits.maxBufferSize } });
  dev.addEventListener('uncapturederror', e => { console.error('GPU: ' + e.error.message); (window.gpuErrors ??= []).push(e.error.message); });
  const load = u => patient(base + u).then(r => { if (!r.ok) throw Error(u + ' ' + r.status); return r.arrayBuffer(); }), join = all => { const long = all.map(b => b.byteLength + 3 & ~3), o = new Uint8Array(4 + 8 * all.length + long.reduce((a, n) => a + n, 0)), v = new DataView(o.buffer); let at = 4 + 8 * all.length; v.setUint32(0, all.length, true); all.forEach((b, i) => { v.setUint32(4 + 8 * i, at, true); v.setUint32(8 + 8 * i, b.byteLength, true); o.set(new Uint8Array(b), at); at += long[i]; }); return o.buffer; };
  const loads = wanted.map(u => Array.isArray(u) ? Promise.all(u.map(load)).then(join) : load(u));
  const { instance } = await WebAssembly.instantiateStreaming(fetch(wasmUrl), {}), x = instance.exports, room = n => { const p = x.blood_alloc(n, 16) >>> 0; if (!p) throw Error('out of memory'); return p; };
  x.__wasm_call_ctors?.();
  const given = (await Promise.all(loads)).flatMap(b => { const p = room(Math.max(1, b.byteLength)); new Uint8Array(x.memory.buffer, p, b.byteLength).set(new Uint8Array(b)); return [p, b.byteLength]; });
  const h = x[begin](...given, ...args), S = sceneText(x, room, h, app + '_start');
  const words = 65536, cmdAt = room(words * 4), dataAt = room(data * 4);
  const buffers = S.buffers.map(([size, use]) => dev.createBuffer({ size, usage: use.split('+').reduce((a, u) => a | GPUBufferUsage[u.toUpperCase()], GPUBufferUsage.COPY_DST) }));
  const shared = new Map(), files = await Promise.all(S.files.map(f => { const k = f.join(); if (!shared.has(k)) shared.set(k, loadFile(dev, base + f[0], ...f.slice(1))); return shared.get(k); }));   // materials that ask for the same pictures get the same copy
  const glow = want.includes('rg11b10ufloat-renderable') ? 'rg11b10ufloat' : 'rgba16float'; for (const s of S.screens) s[0] = s[0] === 'rgba16float' ? glow : s[0] === 'with-alpha' ? 'rgba16float' : s[0];   // half the size where the card can draw to it
  const shaders = S.shaders.map(code => dev.createShaderModule({ code }));
  const ctx = canvas.getContext('webgpu'), format = navigator.gpu.getPreferredCanvasFormat(); ctx.configure({ device: dev, format, alphaMode: 'opaque' });
  const four = o => ({ shaderLocation: o, offset: 0, format: 'float32x4' }), verts = [{ arrayStride: 32, attributes: [four(0), { ...four(1), offset: 16 }] }, { arrayStride: 48, stepMode: 'instance', attributes: [four(2), { ...four(3), offset: 16 }, { ...four(4), offset: 32 }] }];
  const depth = more => ({ format: 'depth32float', depthWriteEnabled: true, depthCompare: 'less', ...more });
  const light = S.corners ? [{ format: glow }, { format: glow }] : [{ format: glow }];
  const four_ = { multisample: { count: 4 } }, solid = { primitive: { cullMode: 'back', frontFace: 'cw' }, depthStencil: depth() }, extra = { arrayStride: 4, stepMode: 'instance', attributes: [{ shaderLocation: 5, offset: 0, format: 'float32' }] };
  const sided = k => ({ cullMode: S.sheer[k] & 1 ? 'none' : 'back', frontFace: 'cw' }), over = { srcFactor: 'one', dstFactor: 'one-minus-src-alpha' };   // S.sheer: 1 both sides, 2 glass, 4 cut, 8 with places in pictures
  const one = { srcFactor: 'one', dstFactor: 'one' }, fade = { srcFactor: 'zero', dstFactor: 'one-minus-src' }, plus = format => ({ format, blend: { color: one, alpha: one } }), strip = { primitive: { topology: 'triangle-strip' } };
  const bones = [{ arrayStride: 8, attributes: [{ shaderLocation: 6, offset: 0, format: 'uint8x4' }, { shaderLocation: 7, offset: 4, format: 'unorm8x4' }] }, { arrayStride: 16, stepMode: 'instance', attributes: [four(8)] }];
  // a shape with places in pictures brings them in slot 5, after its corners in the same buffer
  const wraps = { arrayStride: 16, attributes: [{ shaderLocation: 9, offset: 0, format: 'float32x2' }, { shaderLocation: 10, offset: 8, format: 'unorm8x4' }, { shaderLocation: 11, offset: 12, format: 'float16x2' }] }, streams = (list, k) => S.sheer[k] & 8 ? [...list, null, null, null].slice(0, 5).concat(wraps) : list;
  const make = { bodies: m => ({ vertex: { module: m, buffers: [...verts, null, ...bones] }, ...solid }), shade: m => ({ vertex: { module: m, buffers: verts }, ...solid }), film: m => ({ vertex: { module: m }, fragment: { module: m, targets: [{ format }] } }),
    sky: m => ({ vertex: { module: m }, fragment: { module: m, targets: light }, depthStencil: { ...depth(), depthWriteEnabled: false, depthCompare: 'less-equal' }, ...four_ }),
    lit: (m, i) => ({ vertex: { module: m, buffers: streams(S.levelled[i - 3] === 2 ? [...verts, extra, ...bones] : S.levelled[i - 3] ? [...verts, extra] : verts, i - 3) }, fragment: { module: m, targets: S.sheer[i - 3] & 2 ? light.map(t => ({ ...t, blend: { color: over, alpha: over } })) : light }, primitive: sided(i - 3), depthStencil: depth(S.sheer[i - 3] & 2 ? { depthWriteEnabled: false } : {}), ...four_ }),
    holes: (m, i) => { const k = S.holes[i - S.roles.indexOf('holes')]; return { vertex: { module: m, buffers: streams(S.levelled[k] === 2 ? [...verts, null, ...bones] : verts, k) }, ...(S.sheer[k] & 4 ? { fragment: { module: m, targets: [] } } : {}), primitive: sided(k), depthStencil: depth() }; },
    corner: m => ({ vertex: { module: m }, fragment: { module: m, targets: [{ format: 'rg16float' }] } }), air: m => ({ vertex: { module: m }, fragment: { module: m, targets: [{ format: 'rgba16float' }, { format: 'rgba16float' }] } }), blend: m => ({ vertex: { module: m }, fragment: { module: m, targets: [{ format: 'rgba16float' }] } }), lamps: m => ({ vertex: { module: m }, fragment: { module: m, targets: [plus('rgba16float'), plus('rgba16float')] }, ...strip }), glow: m => ({ vertex: { module: m }, fragment: { module: m, targets: [{ format: glow }] } }), rise: m => ({ vertex: { module: m }, fragment: { module: m, targets: [plus(glow)] } }),
    add: m => ({ vertex: { module: m }, fragment: { module: m, targets: [plus(glow), ...(S.corners ? [{ format: glow, writeMask: 0 }] : [])] }, ...strip, depthStencil: depth({ depthWriteEnabled: false }), ...four_ }), puff: m => ({ vertex: { module: m }, fragment: { module: m, targets: [plus('rgba16float'), { format: 'r8unorm', blend: { color: fade, alpha: fade } }, plus(glow)] }, ...strip }), cells: (m, i) => ({ vertex: { module: m, buffers: streams(verts, i - S.roles.indexOf('cells')) }, fragment: { module: m, targets: [{ format: 'r8unorm', writeMask: 0 }] } }) };
  const pipes = await Promise.all(shaders.map((module, i) => S.roles[i] === 'compute' ? dev.createComputePipelineAsync({ layout: 'auto', compute: { module } }) : dev.createRenderPipelineAsync({ layout: 'auto', ...make[S.roles[i]](module, i) })));
  const T3 = GPUTextureUsage, volumes = S.volumes.map(([w, h, d, format = 'rgba16float']) => dev.createTexture({ size: [w, h, d || 1], dimension: d ? '3d' : '2d', format, usage: T3.TEXTURE_BINDING | T3.STORAGE_BINDING | T3.COPY_DST | T3.COPY_SRC }));
  const samplers = { compare: dev.createSampler({ compare: 'less', magFilter: 'linear', minFilter: 'linear' }), smooth: dev.createSampler({ magFilter: 'linear', minFilter: 'linear', mipmapFilter: 'linear', addressModeU: 'repeat', addressModeV: 'repeat', maxAnisotropy: 8 }), ...Object.fromEntries([['wrap', 'repeat', 'clamp-to-edge'], ['tile', 'repeat', 'repeat'], ['edge', 'clamp-to-edge', 'clamp-to-edge'], ['mips', 'clamp-to-edge', 'clamp-to-edge', 'linear']].map(([k, a, b, m = 'nearest']) => [k, dev.createSampler({ magFilter: 'linear', minFilter: 'linear', mipmapFilter: m, addressModeU: a, addressModeV: b, addressModeW: a })])) };
  let screens = [], groups = [], W = 0, H = 0;
  const resize = () => {
    const w = canvas.width, hh = canvas.height; if (w === W && hh === H) return; W = w; H = hh; x[app + '_size']?.(h, W, H); screens.forEach(t => t.destroy());
    screens = S.screens.map(([f, size, count, layers = 1, mips = 1]) => dev.createTexture({ size: size > 0 ? [size, size, layers] : size < 0 ? [Math.ceil(w / 2 ** -size), Math.ceil(hh / 2 ** -size)] : [w, hh], format: f, mipLevelCount: mips, sampleCount: count, usage: GPUTextureUsage.RENDER_ATTACHMENT | (count > 1 && !((S.corners || S.air || S.battle) && f.startsWith('depth')) ? 0 : GPUTextureUsage.TEXTURE_BINDING) }));
    groups = S.groups.map(([pipe, slot, list]) => list.length ? dev.createBindGroup({ layout: pipes[pipe].getBindGroupLayout(slot), entries: list.map(([kind, i, slot_, layer, level], k) => ({ binding: slot_ ?? k, resource: kind === 'buffer' ? { buffer: buffers[i] } : kind === 'screen' ? screens[i].createView() : kind === 'shadow' ? screens[i].createView({ dimension: '2d-array' }) : kind === 'level' ? screens[i].createView({ dimension: '2d', baseArrayLayer: layer, arrayLayerCount: 1, baseMipLevel: level, mipLevelCount: 1 }) : kind === 'file' ? files[i] : kind === 'volume' ? volumes[i].createView() : samplers[kind] })) }) : null);
  };
  const timing = want.includes('timestamp-query') && { set: dev.createQuerySet({ type: 'timestamp', count: 24 }), buf: dev.createBuffer({ size: 192, usage: GPUBufferUsage.QUERY_RESOLVE | GPUBufferUsage.COPY_SRC }), free: [] };
  const stats = { move: 0, blood: 0, play: 0, gpu: 0, shade: 0, main: 0, film: 0, drawn: 0, commands: 0 };
  const frame = t => {
    resize(); const z = performance.now(); x[app + '_move'](h, t); const a = performance.now(), count = x[app + '_frame'](h, t, W / H, cmdAt, words, dataAt, data), b = performance.now(), mem = x.memory.buffer, C = new Uint32Array(mem, cmdAt, count + 1), enc = dev.createCommandEncoder();
    let pass = null, ordered = false;
    for (let i = 0; i < count;) switch (C[i++]) {
      case 1: dev.queue.writeBuffer(buffers[C[i]], C[i + 1], mem, dataAt + C[i + 2] * 4, C[i + 3] * 4); i += 4; break;
      case 2: { const p = C[i++], T = timing && { timestampWrites: { querySet: timing.set, ...(p < 9 ? { beginningOfPassWriteIndex: p === 8 ? 14 : p * 2 } : {}), ...(p !== 8 ? { endOfPassWriteIndex: p > 8 ? 15 : p * 2 + 1 } : {}) } };
        pass = enc.beginRenderPass(p === 1 ? { colorAttachments: [{ view: screens[1].createView(), resolveTarget: screens[3].createView(), clearValue: [0, 0, 0, 1], loadOp: 'clear', storeOp: 'discard' }, ...(S.corners ? [{ view: screens[4].createView(), resolveTarget: screens[5].createView(), clearValue: [0, 0, 0, 1], loadOp: 'clear', storeOp: 'discard' }] : [])], depthStencilAttachment: { view: screens[2].createView(), depthClearValue: 1, depthLoadOp: 'clear', depthStoreOp: S.corners || S.air || S.battle ? 'store' : 'discard' }, ...T }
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
      case 10: { const p = C[i++]; pass = enc.beginComputePass(timing && p !== 7 ? { timestampWrites: { querySet: timing.set, beginningOfPassWriteIndex: p * 2, ...(p < 7 ? { endOfPassWriteIndex: p * 2 + 1 } : {}) } } : {}); break; }
      case 11: pass.dispatchWorkgroups(C[i], C[i + 1], C[i + 2]); i += 3; break;
      case 12: enc.clearBuffer(buffers[C[i]], C[i + 1], C[i + 2]); i += 3; break;
      case 13: { const a = volumes[C[i]]; enc.copyTextureToTexture({ texture: a }, { texture: volumes[C[i + 1]], origin: [0, C[i + 2], 0] }, [a.width, a.height, a.depthOrArrayLayers]); i += 3; break; }
      case 14: { const layer = C[i++], ends = C[i++]; pass = enc.beginRenderPass({ colorAttachments: [], depthStencilAttachment: { view: screens[0].createView({ dimension: '2d', baseArrayLayer: layer, arrayLayerCount: 1 }), depthClearValue: 1, depthLoadOp: 'clear', depthStoreOp: 'store' },
        ...(timing && ends ? { timestampWrites: { querySet: timing.set, ...(ends & 1 ? { beginningOfPassWriteIndex: 0 } : {}), ...(ends & 2 ? { endOfPassWriteIndex: 1 } : {}) } } : {}) }); break; }
      case 15: pass.drawIndirect(buffers[C[i]], C[i + 1]); i += 2; break;
      case 16: { const a = C[i++], b = C[i++], n = C[i++], to = []; for (let k = 0; k < n; k++, i += 4) to.push({ view: screens[C[i]].createView({ dimension: '2d', baseArrayLayer: C[i + 1], arrayLayerCount: 1, baseMipLevel: C[i + 2], mipLevelCount: 1 }), loadOp: C[i + 3] === 2 ? 'load' : 'clear', clearValue: C[i + 3] ? [1, 1, 1, 1] : [0, 0, 0, 0], storeOp: 'store' });
        pass = enc.beginRenderPass({ colorAttachments: to, ...(timing && (a || b) ? { timestampWrites: { querySet: timing.set, ...(a ? { beginningOfPassWriteIndex: a - 1 } : {}), ...(b ? { endOfPassWriteIndex: b - 1 } : {}) } } : {}) }); break; }
      case 7: pass.end(); ordered = false; break;
      default: throw Error('bad command at ' + (i - 1));
    }
    let read = null;
    if (timing && (read = timing.free.pop() ?? (timing.made = (timing.made ?? 0) + 1, timing.made < 6 ? dev.createBuffer({ size: 192, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST }) : null))) { enc.resolveQuerySet(timing.set, 0, S.battle ? 24 : S.air ? 16 : S.volumes.length ? 14 : S.corners ? 8 : 6, timing.buf, 0); enc.copyBufferToBuffer(timing.buf, 0, read, 0, 192); }
    dev.queue.submit([enc.finish()]);
    if (read) read.mapAsync(GPUMapMode.READ).then(() => { const q = new BigInt64Array(read.getMappedRange()); const ms = (a, b) => { const v = Number(q[b] - q[a]) / 1e6; return v >= 0 && v < 1e4 ? v : 0; }; stats.gpu = ms(0, 5); stats.shade = ms(0, 1); stats.main = ms(2, 3); stats.film = ms(4, 5); if (S.corners) stats.corner = ms(6, 7); if (S.volumes.length) { stats.cells = ms(8, 9); stats.bounce = ms(10, 11); stats.sky = ms(12, 13); } if (S.air) stats.air = ms(14, 15); if (S.battle) { stats.shots = ms(16, 17); stats.smoke = ms(18, 19); stats.glare = ms(20, 21); } read.unmap(); timing.free.push(read); });
    stats.move = a - z; stats.blood = b - a; stats.play = performance.now() - b; stats.drawn = C[count]; stats.commands = count; return stats;
  };
  resize(); return { frame, stats, dev, x, h, memory: () => x.memory.buffer.byteLength };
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
  const all = new Uint8Array(await (loadFile[url] ??= patient(url).then(r => { if (!r.ok) throw Error(url + ' ' + r.status); return r.arrayBuffer(); })));
  if (format.startsWith('image')) return loadImage(dev, size ? all.subarray(at, at + size) : all, format === 'image-srgb' ? 'rgba8unorm-srgb' : 'rgba8unorm');
  const t = dev.createTexture({ size: [size, size, layers], mipLevelCount: mips, format, usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST });
  for (let m = 0; m < mips; m++) { const w = size >> m, row = w * 4; dev.queue.writeTexture({ texture: t, mipLevel: m }, all, { offset: at, bytesPerRow: row, rowsPerImage: w / 4 }, [w, w, layers]); at += row * (w / 4) * layers; }
  return t.createView({ dimension: '2d-array' });
}
/// A picture the browser can read (PNG, JPEG, WebP, AVIF), with its smaller copies, each drawn from the one before.
async function loadImage(dev, bytes, format) {
  const picture = await createImageBitmap(new Blob([bytes]), { colorSpaceConversion: 'none', premultiplyAlpha: 'none' }), { width: w, height: h } = picture, mips = 1 + Math.floor(Math.log2(Math.max(w, h)));
  const t = dev.createTexture({ size: [w, h, 1], mipLevelCount: mips, format, usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST | GPUTextureUsage.RENDER_ATTACHMENT });
  dev.queue.copyExternalImageToTexture({ source: picture }, { texture: t }, [w, h]); picture.close();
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
