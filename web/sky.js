// sky.js: makes one panorama, as `bob.Around.read` takes it, of the six pictures of a sky box. Ask for it among `files` of play(): { sky: 'sky/dusk' } for sky/dusk_px.jpg, _nx, _py, _ny, _pz
// and _nz, { sky: 'sky/dusk', kind: 'png' } for another kind of file, or { sky: [six addresses], bright: 2 } in the order +x, -x, +y, -y, +z, -z. The name it goes by is `sky/0`, `sky/1` and so
// on, in the order they are asked for. Pictures of this sort know nothing brighter than white: bright says how bright that is, and glow, 0 to start with, how many times more the very brightest.
import { patient } from './bob.js';
let made = 0;
export async function sky({ sky: from, kind = 'jpg', bright = 1, glow = 0 }, base = '') {
  const file = `sky/${made++}`, urls = Array.isArray(from) ? from : ['px', 'nx', 'py', 'ny', 'pz', 'nz'].map(s => `${from}_${s}.${kind}`);
  const sides = await Promise.all(urls.map(async u => {
    const r = await patient(/^(data|blob|https?):/.test(u) ? u : base + u); if (!r.ok) throw Error(u + ' ' + r.status);
    const p = await createImageBitmap(await r.blob(), { colorSpaceConversion: 'none', premultiplyAlpha: 'none' }), k = Math.min(1, 1024 / p.width), n = Math.max(1, Math.round(p.width * k)), c = new OffscreenCanvas(n, n).getContext('2d', { willReadFrequently: true });
    c.drawImage(p, 0, 0, n, n); p.close(); return { n, dots: c.getImageData(0, 0, n, n).data };
  }));
  // light, not what the file holds
  const light = new Float32Array(256).map((_, i) => { const v = i / 255; return (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4) * bright; });
  const wide = Math.max(16, Math.min(4096, sides[0].n * 4)), high = wide / 2, head = new TextEncoder().encode(`#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y ${high} +X ${wide}\n`), bytes = new Uint8Array(head.length + wide * high * 4); bytes.set(head);
  const turns = Array.from({ length: wide }, (_, x) => { const a = ((x + 0.5) / wide * 2 - 1) * Math.PI; return [Math.sin(a), Math.cos(a)]; });
  let at = head.length;
  for (let y = 0; y < high; y++) {
    const a = (y + 0.5) / high * Math.PI, across = Math.sin(a), up = Math.cos(a);
    for (let x = 0; x < wide; x++, at += 4) {
      const dx = turns[x][0] * across, dz = turns[x][1] * across, X = Math.abs(dx), Y = Math.abs(up), Z = Math.abs(dz); let f, u, v, m;
      if (X >= Y && X >= Z) { m = X; f = dx > 0 ? 0 : 1; u = dx > 0 ? -dz : dz; v = -up; } else if (Y >= Z) { m = Y; f = up > 0 ? 2 : 3; u = dx; v = up > 0 ? dz : -dz; } else { m = Z; f = dz > 0 ? 4 : 5; u = dz > 0 ? dx : -dx; v = -up; }
      // the mean of the four dots nearest
      const { n, dots } = sides[f], s = Math.max(0, Math.min(n - 1, (u / m + 1) * n / 2 - 0.5)), t = Math.max(0, Math.min(n - 1, (v / m + 1) * n / 2 - 0.5)), s0 = s | 0, t0 = t | 0, p = s - s0, q = t - t0, i = (t0 * n + s0) * 4, r = s0 < n - 1 ? 4 : 0, d = t0 < n - 1 ? n * 4 : 0;
      const w0 = (1 - p) * (1 - q), w1 = p * (1 - q), w2 = (1 - p) * q, w3 = p * q;
      let R = light[dots[i]] * w0 + light[dots[i + r]] * w1 + light[dots[i + d]] * w2 + light[dots[i + r + d]] * w3, G = light[dots[i + 1]] * w0 + light[dots[i + r + 1]] * w1 + light[dots[i + d + 1]] * w2 + light[dots[i + r + d + 1]] * w3, B = light[dots[i + 2]] * w0 + light[dots[i + r + 2]] * w1 + light[dots[i + d + 2]] * w2 + light[dots[i + r + d + 2]] * w3;
      if (glow) { const k = 1 + glow * (Math.max(R, G, B) / bright) ** 16; R *= k; G *= k; B *= k; }
      const top = Math.max(R, G, B); if (top < 1e-6) continue;   // black is four zeros
      // the largest of the three is 128 or more, so no row can be taken for a packed one
      let e = Math.floor(Math.log2(top)) + 1, k = 256 / 2 ** e; if (top * k >= 256) { e++; k /= 2; } bytes[at] = R * k; bytes[at + 1] = G * k; bytes[at + 2] = B * k; bytes[at + 3] = e + 128;
    }
  }
  return { file, bytes: bytes.buffer };
}
