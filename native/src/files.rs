//! Pictures from the disk to the graphics card.
use crate::{card::format_of, disk, film::Film};
use serde_json::Value;
use std::collections::HashMap;
use wgpu::*;

pub struct Files { pub views: Vec<TextureView>, pub live: HashMap<String, Texture>, pub films: Vec<(Film, Texture)> }
/// Materials that ask for the same picture get the same copy. own: what was made here and not read.
pub fn load_all(dev: &Device, queue: &Queue, files: &[Value], base: &str, own: &HashMap<String, Vec<u8>>) -> Result<Files, String> {
    let (mut keys, mut names): (Vec<&Value>, Vec<&str>) = (vec![], vec![]);
    for f in files {
        if !keys.contains(&f) { keys.push(f); }
        let n = f[0].as_str().unwrap_or("");
        if !matches!(f[1].as_str(), Some("live" | "video" | "plain" | "plain-srgb")) && !own.contains_key(n) && !names.contains(&n) { names.push(n); }
    }
    let read: HashMap<&str, Vec<u8>> = disk::spread(&names, |n| disk::read(&format!("{base}{n}")).map(|b| (*n, b))).into_iter().collect::<Result<_, _>>()?;
    enum One { Still(Texture), Live(String, Texture), Film(Film, Texture) }
    let made = disk::spread(&keys, |f| -> Result<One, String> {
        let (name, format) = (f[0].as_str().unwrap_or(""), f[1].as_str().unwrap_or(""));
        let n = |k: usize| f[k].as_u64().unwrap_or(0) as u32;
        // black until something is painted into it
        if format == "live" { return Ok(One::Live(name.into(), blank(dev, n(2), n(3)))); }
        if format == "video" { let v = Film::open(&format!("{base}{name}"))?; let t = blank(dev, v.size.0, v.size.1); return Ok(One::Film(v, t)); }
        if format.starts_with("plain") {
            let t = texture(dev, 1, 1, 1, 1, if format == "plain" { TextureFormat::Rgba8Unorm } else { TextureFormat::Rgba8UnormSrgb }, TextureUsages::empty());
            crate::around::write(queue, &t, 0, &u32::from_str_radix(name.trim_start_matches('#'), 16).map_err(|e| format!("{name}: {e}"))?.to_be_bytes(), 4, 1, 1);
            return Ok(One::Still(t));
        }
        let (all, at) = (own.get(name).unwrap_or_else(|| &read[name]), f[5].as_u64().unwrap_or(0) as usize);
        Ok(One::Still(if format.starts_with("image") { picture(dev, queue, if n(2) > 0 { all.get(at..at + n(2) as usize).ok_or(format!("{name} is cut short"))? } else { all }, format.starts_with("image-srgb"), format.ends_with("-over"), name, base).map_err(|e| format!("{name}: {e}"))? } else { packed(dev, queue, all, at, format, n(2), n(3), n(4)) }))
    });
    let (mut views, mut o) = (vec![], Files { views: vec![], live: HashMap::new(), films: vec![] });
    for m in made {
        let t = match m? { One::Still(t) => t, One::Live(n, t) => { o.live.insert(n, t.clone()); t } One::Film(v, t) => { o.films.push((v, t.clone())); t } };
        views.push(t.create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..Default::default() }));
    }
    o.views = files.iter().map(|f| views[keys.iter().position(|k| *k == f).unwrap()].clone()).collect();
    Ok(o)
}
fn blank(dev: &Device, width: u32, height: u32) -> Texture {
    dev.create_texture(&TextureDescriptor { label: None, size: Extent3d { width, height, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2, format: TextureFormat::Rgba8UnormSrgb, usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT, view_formats: &[TextureFormat::Rgba8Unorm] })
}
/// A picture that stays squeezed on the graphics card, as native/prepare.mjs wrote it.
fn squeezed(dev: &Device, queue: &Queue, b: &[u8], colour: bool) -> Result<Texture, String> {
    let n = |i: usize| b.get(i..i + 4).map_or(0, |q| u32::from_le_bytes(q.try_into().unwrap()));
    let (name, w, h, sizes) = (String::from_utf8_lossy(b.get(4..20).ok_or("broken")?).trim().to_string(), n(20), n(24), n(28));
    let f = match name.as_str() { "bc7-rgba-unorm" => TextureFormat::Bc7RgbaUnorm, "bc1-rgba-unorm" => TextureFormat::Bc1RgbaUnorm, "rgba8unorm" => return shrunk(dev, queue, b.get(48..48 + (w * h * 4) as usize).ok_or("broken")?.to_vec(), w, h, colour), o => return Err(format!("no format called {o}")) };
    let t = texture(dev, w, h, 1, sizes, if colour { f.add_srgb_suffix() } else { f }, TextureUsages::empty());
    let mut at = 32 + 16 * sizes as usize;
    for m in 0..sizes { let k = 32 + 16 * m as usize; let long = n(k + 12) as usize; crate::around::write(queue, &t, m, b.get(at..at + long).ok_or("broken")?, n(k + 8), n(k), n(k + 4)); at += long; }
    Ok(t)
}
fn texture(dev: &Device, width: u32, height: u32, layers: u32, mips: u32, format: TextureFormat, more: TextureUsages) -> Texture {
    dev.create_texture(&TextureDescriptor { label: None, size: Extent3d { width, height, depth_or_array_layers: layers }, mip_level_count: mips, sample_count: 1, dimension: TextureDimension::D2, format, usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | more, view_formats: &[] })
}
/// Layers squeezed beforehand, or bare: each smaller copy of all of them after the one before.
#[allow(clippy::too_many_arguments)]
fn packed(dev: &Device, queue: &Queue, all: &[u8], mut at: usize, format: &str, size: u32, layers: u32, mips: u32) -> Texture {
    let f = format_of(format);
    let t = texture(dev, size, size, layers, mips, f, TextureUsages::empty());
    let (across, block) = (f.block_dimensions().0, f.block_copy_size(None).unwrap_or(4));
    for m in 0..mips {
        let w = (size >> m).max(1);
        let n = w.div_ceil(across);
        let long = (n * n * block * layers) as usize;
        queue.write_texture(TexelCopyTextureInfo { mip_level: m, ..t.as_image_copy() }, &all[at..at + long], TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(n * block), rows_per_image: Some(n) }, Extent3d { width: n * across, height: n * across, depth_or_array_layers: layers });
        at += long;
    }
    t
}
/// A PNG, JPEG or WebP with its smaller copies.
fn picture(dev: &Device, queue: &Queue, bytes: &[u8], colour: bool, over: bool, name: &str, base: &str) -> Result<Texture, String> {
    if bytes.starts_with(&[0xab, b'K', b'T', b'X', b' ', b'2']) { return squeezed(dev, queue, &disk::ktx2(name, base, bytes)?, colour); }
    let mut i = image::load_from_memory(bytes).map_err(|e| e.to_string())?.into_rgba8();
    if over { image::imageops::flip_vertical_in_place(&mut i); }
    let (w, h) = i.dimensions();
    shrunk(dev, queue, i.into_raw(), w, h, colour)
}
/// Bare dots with their smaller copies, each the mean of the one before; colours are light while they are added up.
fn shrunk(dev: &Device, queue: &Queue, mut a: Vec<u8>, mut w: u32, mut h: u32, colour: bool) -> Result<Texture, String> {
    let mips = 1 + w.max(h).ilog2();
    let t = texture(dev, w, h, 1, mips, if colour { TextureFormat::Rgba8UnormSrgb } else { TextureFormat::Rgba8Unorm }, TextureUsages::empty());
    let light: Vec<f32> = (0..256).map(|v| { let v = v as f32 / 255.0; if !colour { v } else if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }).collect();
    let back: Vec<u8> = (0..4097).map(|v| { let v = v as f32 / 4096.0; ((if !colour { v } else if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }) * 255.0 + 0.5) as u8 }).collect();
    for m in 0..mips {
        queue.write_texture(TexelCopyTextureInfo { mip_level: m, ..t.as_image_copy() }, &a, TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: Some(h) }, Extent3d { width: w, height: h, depth_or_array_layers: 1 });
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let mut o = vec![0u8; (nw * nh * 4) as usize];
        for y in 0..nh { for x in 0..nw { for c in 0..4u32 {
            let q = |x: u32, y: u32| a[((y.min(h - 1) * w + x.min(w - 1)) * 4 + c) as usize] as usize;
            let four = [q(x * 2, y * 2), q(x * 2 + 1, y * 2), q(x * 2, y * 2 + 1), q(x * 2 + 1, y * 2 + 1)];
            o[((y * nw + x) * 4 + c) as usize] = if c == 3 { (four.iter().sum::<usize>() / 4) as u8 } else { back[(four.iter().map(|&v| light[v]).sum::<f32>() * 1024.0 + 0.5) as usize] };
        } } }
        (a, w, h) = (o, nw, nh);
    }
    Ok(t)
}
