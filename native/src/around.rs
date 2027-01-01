//! Light from a picture of the surroundings, as web/bob.js makes it: six pictures a size out of an .env, or a panorama (.hdr) blurred on the graphics card for rougher and rougher surfaces. And web/sky.js: a panorama of the six pictures of a sky box.
use crate::disk;
use serde_json::Value;
use wgpu::*;

fn one(t: &Texture, mip: u32, layer: u32) -> TextureView { t.create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2), base_mip_level: mip, mip_level_count: Some(1), base_array_layer: layer, array_layer_count: Some(1), ..Default::default() }) }
fn texture(dev: &Device, w: u32, h: u32, layers: u32, mips: u32, format: TextureFormat, usage: TextureUsages) -> Texture {
    dev.create_texture(&TextureDescriptor { label: None, size: Extent3d { width: w, height: h, depth_or_array_layers: layers }, mip_level_count: mips, sample_count: 1, dimension: TextureDimension::D2, format, usage: usage | TextureUsages::TEXTURE_BINDING, view_formats: &[] })
}
pub fn write(queue: &Queue, t: &Texture, mip: u32, bytes: &[u8], row: u32, w: u32, h: u32) {
    queue.write_texture(TexelCopyTextureInfo { mip_level: mip, ..t.as_image_copy() }, bytes, TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None }, Extent3d { width: w, height: h, depth_or_array_layers: 1 });
}
/// A program that fills a picture: three corners, `fs` or another.
pub fn filler(dev: &Device, code: &str, entry: &str, format: TextureFormat) -> RenderPipeline {
    let module = dev.create_shader_module(ShaderModuleDescriptor { label: None, source: ShaderSource::Wgsl(code.into()) });
    dev.create_render_pipeline(&RenderPipelineDescriptor { label: None, layout: None, vertex: VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] }, primitive: Default::default(), depth_stencil: None, multisample: Default::default(), fragment: Some(FragmentState { module: &module, entry_point: Some(entry), compilation_options: Default::default(), targets: &[Some(format.into())] }), multiview: None, cache: None })
}
pub fn fill(dev: &Device, enc: &mut CommandEncoder, pipe: &RenderPipeline, to: &TextureView, given: &[BindingResource]) {
    let entries: Vec<BindGroupEntry> = given.iter().enumerate().map(|(k, r)| BindGroupEntry { binding: k as u32, resource: r.clone() }).collect();
    let group = dev.create_bind_group(&BindGroupDescriptor { label: None, layout: &pipe.get_bind_group_layout(0), entries: &entries });
    let mut pass = enc.begin_render_pass(&RenderPassDescriptor { label: None, color_attachments: &[Some(RenderPassColorAttachment { view: to, resolve_target: None, ops: Operations { load: LoadOp::Clear(Color::TRANSPARENT), store: StoreOp::Store } })], depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None });
    pass.set_pipeline(pipe);
    pass.set_bind_group(0, &group, &[]);
    pass.draw(0..3, 0..1);
}

const HALF: TextureFormat = TextureFormat::Rgba16Float;
const PACKED: &str = "@group(0) @binding(0) var packed: texture_2d<f32>;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0); }
@fragment fn fs(@builtin(position) p: vec4f) -> @location(0) vec4f { let q = vec2i(p.xy); let c = textureLoad(packed, vec2i(q.x, i32(textureDimensions(packed).y) - 1 - q.y), 0); return vec4f(pow(c.rgb, vec3f(2.2)) / max(c.a, 1.0 / 255.0), 1.0); }";
const BLUR: &str = "@group(0) @binding(0) var from_: texture_2d<f32>; @group(0) @binding(1) var smooth_: sampler; @group(0) @binding(2) var<uniform> K: vec4f;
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
}";

/// places: where each of its pictures lies, if it is made of pictures.
pub fn load(dev: &Device, queue: &Queue, all: &[u8], wide: u32, mips: u32, places: &[Value]) -> Result<TextureView, String> {
    let cube = texture(dev, wide, wide, 6, mips, HALF, TextureUsages::RENDER_ATTACHMENT);
    let mut enc = dev.create_command_encoder(&Default::default());
    if !places.is_empty() {
        let pipe = filler(dev, PACKED, "fs", HALF);
        let pictures = disk::spread(places, |q| { let (at, long) = (q[0].as_u64().unwrap_or(0) as usize, q[1].as_u64().unwrap_or(0) as usize); image::load_from_memory(all.get(at..at + long).unwrap_or(&[])).map(|i| i.into_rgba8()).map_err(|e| format!("a picture of the surroundings: {e}")) });
        for (k, p) in pictures.into_iter().enumerate() {
            let (p, k) = (p?, k as u32);
            let t = texture(dev, p.width(), p.height(), 1, 1, TextureFormat::Rgba8Unorm, TextureUsages::COPY_DST);
            write(queue, &t, 0, &p, p.width() * 4, p.width(), p.height());
            fill(dev, &mut enc, &pipe, &one(&cube, k / 6, k % 6), &[BindingResource::TextureView(&t.create_view(&Default::default()))]);
        }
    } else {
        let (w, h, dots) = panorama(all).ok_or("the surroundings are neither .env nor .hdr")?;
        let sizes = 1 + w.max(h).ilog2();
        let raw = texture(dev, w, h, 1, 1, TextureFormat::Rgb9e5Ufloat, TextureUsages::COPY_DST);
        write(queue, &raw, 0, &dots, w * 4, w, h);
        let flat = texture(dev, w, h, 1, sizes, HALF, TextureUsages::RENDER_ATTACHMENT);
        let (halve, side) = (filler(dev, BLUR, "half_", HALF), filler(dev, BLUR, "side", HALF));
        let smooth = dev.create_sampler(&SamplerDescriptor { address_mode_u: AddressMode::Repeat, mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, mipmap_filter: FilterMode::Linear, ..Default::default() });
        for m in 0..sizes { fill(dev, &mut enc, &halve, &one(&flat, m, 0), &[BindingResource::TextureView(&if m > 0 { one(&flat, m - 1, 0) } else { raw.create_view(&Default::default()) }), BindingResource::Sampler(&smooth)]); }
        let from = flat.create_view(&Default::default());
        for m in 0..mips { for f in 0..6 {
            let k = [f as f32, if m > 0 { (2f32.powf(m as f32 / 0.8) / wide as f32).min(1.0) } else { 0.0 }, w as f32 / std::f32::consts::TAU, (w as f32 / 4.0 / wide as f32).log2().max(0.0)];
            let b = dev.create_buffer(&BufferDescriptor { label: None, size: 16, usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST, mapped_at_creation: false });
            queue.write_buffer(&b, 0, &k.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>());
            fill(dev, &mut enc, &side, &one(&cube, m, f), &[BindingResource::TextureView(&from), BindingResource::Sampler(&smooth), b.as_entire_binding()]);
        } }
    }
    queue.submit([enc.finish()]);
    Ok(cube.create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::Cube), ..Default::default() }))
}
/// An .hdr: its size, and its dots as three nine-bit numbers with a common exponent.
fn panorama(all: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let mut at = all.windows(2).position(|w| w == b"\n\n")? + 2;
    let end = at + all[at..].iter().position(|&b| b == 10)?;
    let size: Vec<&str> = std::str::from_utf8(&all[at..end]).ok()?.split_whitespace().collect();
    let (h, w) = match size[..] { ["-Y", h, "+X", w] => (h.parse::<usize>().ok()?, w.parse::<usize>().ok()?), _ => return None };
    at = end + 1;
    let (mut o, mut row) = (Vec::with_capacity(w * h * 4), vec![0u8; w * 4]);
    for _ in 0..h {
        if all.get(at..at + 3).is_some_and(|q| q[0] == 2 && q[1] == 2 && q[2] < 128) {
            at += 4;
            for c in 0..4 { let mut x = 0; while x < w {
                let n = *all.get(at)? as usize;
                at += 1;
                if n > 128 { let v = *all.get(at)?; at += 1; for _ in 0..n - 128 { *row.get_mut(4 * x + c)? = v; x += 1; } } else { if n == 0 { return None; } for _ in 0..n { *row.get_mut(4 * x + c)? = *all.get(at)?; at += 1; x += 1; } }
            } }
        } else { row.copy_from_slice(all.get(at..at + w * 4)?); at += w * 4; }
        for q in row.chunks_exact(4) {
            let (r, g, b, e) = (q[0] as u32, q[1] as u32, q[2] as u32, q[3] as i32 - 113);
            o.extend((if e > 31 { u32::MAX } else if e >= 0 { r << 1 | g << 10 | b << 19 | (e as u32) << 27 } else if e > -8 { let s = -e as u32; r << 1 >> s | (g << 1 >> s) << 9 | (b << 1 >> s) << 18 } else { 0 }).to_le_bytes());
        }
    }
    Some((w as u32, h as u32, o))
}

/// Six pictures of a sky box as one panorama, for `bob.Around.read`. wish: `sky/dusk`, or as the page writes it, {"sky": "sky/dusk", "kind": "png", "bright": 2, "glow": 0}. Its name is `sky/0` and so on.
pub fn sky(wish: &Value, number: usize, base: &str) -> Result<(String, Vec<u8>), String> {
    let q = |k: &str, or: f64| wish[k].as_f64().unwrap_or(or) as f32;
    let (bright, glow, kind) = (q("bright", 1.0), q("glow", 0.0), wish["kind"].as_str().unwrap_or("jpg"));
    let names: Vec<String> = match &wish["sky"] { Value::Array(a) => a.iter().map(|v| v.as_str().unwrap_or("").into()).collect(), v => { let n = v.as_str().ok_or("a sky wants a name")?; ["px", "nx", "py", "ny", "pz", "nz"].map(|s| format!("{n}_{s}.{kind}")).into() } };
    if names.len() != 6 { return Err("a sky has six pictures".into()); }
    let sides = disk::spread(&names, |n| -> Result<(usize, Vec<u8>), String> {
        let i = image::load_from_memory(&disk::read(&format!("{base}{n}"))?).map_err(|e| format!("{n}: {e}"))?.into_rgba8();
        let w = i.width().min(1024);
        Ok((w as usize, if i.dimensions() == (w, w) { i } else { image::imageops::resize(&i, w, w, image::imageops::FilterType::Triangle) }.into_raw()))
    }).into_iter().collect::<Result<Vec<_>, _>>()?;
    // light, not what the file holds
    let light: Vec<f32> = (0..256).map(|v| { let v = v as f32 / 255.0; (if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }) * bright }).collect();
    let wide = (sides[0].0 * 4).clamp(16, 4096);
    let high = wide / 2;
    let pi = std::f32::consts::PI;
    let rows = disk::spread(&(0..high).collect::<Vec<_>>(), |&y| {
        let a = (y as f32 + 0.5) / high as f32 * pi;
        let (across, up) = a.sin_cos();
        let mut o = vec![0u8; wide * 4];
        for x in 0..wide {
            let t = ((x as f32 + 0.5) / wide as f32 * 2.0 - 1.0) * pi;
            let (dx, dz) = (t.sin() * across, t.cos() * across);
            let (ax, ay, az) = (dx.abs(), up.abs(), dz.abs());
            let (f, u, v, m) = if ax >= ay && ax >= az { if dx > 0.0 { (0, -dz, -up, ax) } else { (1, dz, -up, ax) } } else if ay >= az { if up > 0.0 { (2, dx, dz, ay) } else { (3, dx, -dz, ay) } } else if dz > 0.0 { (4, dx, -up, az) } else { (5, -dx, -up, az) };
            // the mean of the four dots nearest
            let (n, dots) = (&sides[f].0, &sides[f].1);
            let place = |u: f32| ((u / m + 1.0) * *n as f32 / 2.0 - 0.5).clamp(0.0, *n as f32 - 1.0);
            let (s, t) = (place(u), place(v));
            let (s0, t0) = (s as usize, t as usize);
            let (p, q, i) = (s.fract(), t.fract(), (t0 * n + s0) * 4);
            let (r, d) = (if s0 < n - 1 { 4 } else { 0 }, if t0 < n - 1 { n * 4 } else { 0 });
            let mut c = [0, 1, 2].map(|j| { let l = |k: usize| light[dots[i + k + j] as usize]; (l(0) * (1.0 - p) + l(r) * p) * (1.0 - q) + (l(d) * (1.0 - p) + l(r + d) * p) * q });
            let top = |c: &[f32; 3]| c[0].max(c[1]).max(c[2]);
            if glow > 0.0 { let k = 1.0 + glow * (top(&c) / bright).powi(16); c = c.map(|v| v * k); }
            let most = top(&c);
            if most < 1e-6 { continue; }
            // the largest of the three is 128 or more, so no row can be taken for a packed one
            let mut e = most.log2().floor() as i32 + 1;
            let mut k = 256.0 / 2f32.powi(e);
            if most * k >= 256.0 { e += 1; k /= 2.0; }
            o[x * 4..x * 4 + 4].copy_from_slice(&[(c[0] * k) as u8, (c[1] * k) as u8, (c[2] * k) as u8, (e + 128).clamp(0, 255) as u8]);
        }
        o
    });
    let mut o = format!("#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y {high} +X {wide}\n").into_bytes();
    for r in rows { o.extend(r); }
    Ok((format!("sky/{number}"), o))
}
