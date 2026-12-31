// unpack.js: turns models Blood cannot read as they are into plain ones in one piece (.glb), before Blood sees them: text with its numbers beside it (.gltf), and shapes squeezed
// by Draco or meshopt. Also opens KTX2 pictures. bob.js fetches this file only for such a model or picture, and this file only the decoder that is asked for.
import { patient } from './bob.js';
const beside = f => new URL('./decoders/' + f, import.meta.url).href, once = {};
const script = (file, name) => once[file] ??= new Promise((ok, no) => { const s = document.createElement('script'); s.src = beside(file); s.onload = () => ok(globalThis[name]); s.onerror = () => no(Error('cannot load ' + s.src)); document.head.append(s); });
const draco = () => once.draco ??= script('draco_decoder.js', 'DracoDecoderModule').then(make => make({ locateFile: beside }));
const meshopt = () => once.meshopt ??= script('meshopt_decoder.js', 'MeshoptDecoder').then(async m => (await m.ready, m));
const basis = () => once.basis ??= Promise.all([import('./decoders/basis.js'), patient(beside('basis.wasm')).then(r => { if (!r.ok) throw Error('basis.wasm ' + r.status); return r.arrayBuffer(); })]).then(([m, wasmBinary]) => m.default({ wasmBinary })).then(m => (m.initializeBasis(), m));
const SQUEEZE = ['EXT_meshopt_compression', 'KHR_meshopt_compression'], DRACO = 'KHR_draco_mesh_compression';

/// bytes: a .gltf or .glb. url: where it came from, for what lies beside it. Pictures that are files of their own stay that.
export async function whole(bytes, url) {
  const get = u => patient(u.startsWith('data:') ? u : new URL(u, new URL(url, location.href))).then(r => { if (!r.ok) throw Error(u.slice(0, 60) + ' ' + r.status); return r.arrayBuffer(); }).then(b => new Uint8Array(b));
  const view = new DataView(bytes), glb = view.getUint32(0, true) === 0x46546c67, long = glb ? view.getUint32(12, true) : 0, d = JSON.parse(new TextDecoder().decode(glb ? new Uint8Array(bytes, 20, long) : bytes));
  // a buffer without an address is the rest of the .glb, or only stands for what meshopt will put there
  const buffers = await Promise.all((d.buffers ?? []).map((b, i) => b.uri ? get(b.uri) : glb && i === 0 && bytes.byteLength > 28 + long ? new Uint8Array(bytes, 28 + long, view.getUint32(20 + long, true)) : new Uint8Array(0)));
  const views = d.bufferViews ??= [], parts = []; let at = 0;
  const add = b => { parts.push([at, b]); const from = at; at += b.byteLength + 3 & ~3; return from; }, fresh = b => { views.push({ buffer: 0, byteOffset: add(b), byteLength: b.byteLength }); return views.length - 1; };
  const cut = q => buffers[q.buffer].subarray(q.byteOffset ?? 0, (q.byteOffset ?? 0) + q.byteLength);
  const faces = (d.meshes ?? []).flatMap(m => m.primitives).filter(p => p.extensions?.[DRACO]), gone = new Set(faces.map(p => p.extensions[DRACO].bufferView)), squeezed = new Map([...gone].map(i => [i, cut(views[i])]));
  for (const [i, v] of views.entries()) {
    const name = SQUEEZE.find(n => v.extensions?.[n]); let b;
    if (name) { const q = v.extensions[name]; b = new Uint8Array(q.count * q.byteStride); (await meshopt()).decodeGltfBuffer(b, q.count, q.byteStride, cut(q), q.mode, q.filter); delete v.extensions; if (q.mode === 'ATTRIBUTES') v.byteStride = q.byteStride; } else b = gone.has(i) ? new Uint8Array(0) : cut(v);
    v.buffer = 0; v.byteOffset = add(b); v.byteLength = b.byteLength;
  }
  if (faces.length) {
    const m = await draco(), made = new Map();
    for (const p of faces) {
      const { bufferView, attributes } = p.extensions[DRACO], key = JSON.stringify([bufferView, attributes, p.indices, p.attributes]); delete p.extensions[DRACO];
      if (made.has(key)) continue; made.set(key, 1);   // the same numbers, already in their place
      const from = squeezed.get(bufferView), decoder = new m.Decoder(), buffer = new m.DecoderBuffer(), mesh = new m.Mesh();
      try {
        buffer.Init(from, from.length); const ok = decoder.DecodeBufferToMesh(buffer, mesh); if (!ok.ok()) throw Error('Draco: ' + ok.error_msg());
        const n = mesh.num_points(), take = (size, fill) => { const q = m._malloc(size); try { fill(q); return m.HEAPU8.slice(q, q + size); } finally { m._free(q); } }, put = (list, bytes, type, count) => { const a = d.accessors[list]; a.bufferView = fresh(bytes); a.byteOffset = 0; a.componentType = type; a.count = count; };
        if (p.indices === undefined) { d.accessors.push({ type: 'SCALAR' }); p.indices = d.accessors.length - 1; }
        const corners = mesh.num_faces() * 3; put(p.indices, take(corners * 4, q => decoder.GetTrianglesUInt32Array(mesh, corners * 4, q)), 5125, corners); p.mode = 4;
        const kinds = { 5120: [m.DT_INT8, 1], 5121: [m.DT_UINT8, 1], 5122: [m.DT_INT16, 2], 5123: [m.DT_UINT16, 2], 5125: [m.DT_UINT32, 4], 5126: [m.DT_FLOAT32, 4] };
        for (const [name, id] of Object.entries(attributes)) { const a = d.accessors[p.attributes[name]], [type, wide] = kinds[a.componentType], attr = decoder.GetAttributeByUniqueId(mesh, id), size = n * attr.num_components() * wide; put(p.attributes[name], take(size, q => decoder.GetAttributeDataArrayForAllPoints(mesh, attr, type, size, q)), a.componentType, n); }
      } finally { m.destroy(mesh); m.destroy(buffer); m.destroy(decoder); }
    }
  }
  for (const p of d.images ?? []) if (p.uri?.startsWith('data:')) { p.bufferView = fresh(await get(p.uri)); delete p.uri; }
  d.buffers = [{ byteLength: at }]; const j = new TextEncoder().encode(JSON.stringify(d)), text = j.length + 3 & ~3, o = new Uint8Array(28 + text + at), v = new DataView(o.buffer);
  [0x46546c67, 2, o.length, text, 0x4e4f534a].forEach((n, i) => v.setUint32(i * 4, n, true)); o.fill(32, 20, 20 + text); o.set(j, 20); v.setUint32(20 + text, at, true); v.setUint32(24 + text, 0x4e4942, true); for (const [k, b] of parts) o.set(b, 28 + text + k); return o.buffer;
}

/// A KTX2 picture of the Basis kind as the graphics card can best take it: { format, levels: [{ width, height, bytes, row }] }. It stays small there too, unless it comes without its
/// smaller copies or with sides that are no multiple of four: then it is laid out plainly (format rgba8unorm) and whoever asked makes them.
export async function ktx2(bytes, has) {
  const m = await basis(), f = new m.KTX2File(bytes);
  try {
    if (!f.isValid()) throw Error('a KTX2 picture that is not of the Basis kind (ETC1S or UASTC)');
    const w = f.getWidth(), h = f.getHeight(), count = f.getLevels(), clear = f.getHasAlpha(), small = (count > 1 || Math.max(w, h) <= 4) && w % 4 === 0 && h % 4 === 0;
    const [kind, format, block] = !small ? [13, 'rgba8unorm', 0] : has('texture-compression-bc') ? f.isUASTC() || clear ? [6, 'bc7-rgba-unorm', 16] : [2, 'bc1-rgba-unorm', 8] : has('texture-compression-astc') ? [10, 'astc-4x4-unorm', 16] : has('texture-compression-etc2') ? [1, 'etc2-rgba8unorm', 16] : [13, 'rgba8unorm', 0];
    if (!f.startTranscoding()) throw Error('a KTX2 picture that cannot be opened');
    const levels = []; for (let k = 0; k < count; k++) {
      const width = Math.max(1, w >> k), height = Math.max(1, h >> k), out = new Uint8Array(f.getImageTranscodedSizeInBytes(k, 0, 0, kind)); if (!f.transcodeImage(out, k, 0, 0, kind, 0, -1, -1)) throw Error('a KTX2 picture that cannot be read');
      levels.push({ width: block ? width + 3 & ~3 : width, height: block ? height + 3 & ~3 : height, bytes: out, row: block ? Math.ceil(width / 4) * block : width * 4 });
    }
    return { format, levels, width: w, height: h };
  } finally { f.close(); f.delete(); }
}
