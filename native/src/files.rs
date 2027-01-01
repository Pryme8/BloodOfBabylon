//! Pictures from the disk to the graphics card.
use crate::card::format_of;
use serde_json::Value;
use std::collections::HashMap;
use wgpu::*;

/// Materials that ask for the same picture get the same copy.
pub fn load_all(dev: &Device, queue: &Queue, files: &[Value], base: &str, own: &HashMap<String, Vec<u8>>) -> Result<Vec<TextureView>, String> {
    let mut read: HashMap<String, Vec<u8>> = HashMap::new();
    let mut made: HashMap<String, TextureView> = HashMap::new();
    let mut out = vec![];
    for f in files {
        let key = f.to_string();
        if !made.contains_key(&key) {
            let (name, format) = (f[0].as_str().unwrap_or(""), f[1].as_str().unwrap_or(""));
            let n = |k: usize| f[k].as_u64().unwrap_or(0) as u32;
            let view = if format == "live" || format == "video" {
                // black until something is painted into it
                let (w, h) = if format == "live" { (n(2), n(3)) } else { (16, 16) };
                texture(dev, w, h, 1, 1, TextureFormat::Rgba8UnormSrgb, TextureUsages::empty())
            } else {
                if !read.contains_key(name) && !own.contains_key(name) { read.insert(name.into(), std::fs::read(format!("{base}{name}")).map_err(|e| format!("{base}{name}: {e}"))?); }
                let (all, at) = (own.get(name).unwrap_or_else(|| &read[name]), f[5].as_u64().unwrap_or(0) as usize);
                if format.starts_with("image") { picture(dev, queue, if n(2) > 0 { &all[at..at + n(2) as usize] } else { all }, format == "image-srgb").map_err(|e| format!("{name}: {e}"))? } else { packed(dev, queue, all, at, format, n(2), n(3), n(4)) }
            };
            made.insert(key.clone(), view.create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..Default::default() }));
        }
        out.push(made[&key].clone());
    }
    Ok(out)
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
/// A PNG or JPEG with its smaller copies, each the mean of the one before; colours are light while they are added up.
fn picture(dev: &Device, queue: &Queue, bytes: &[u8], colour: bool) -> Result<Texture, String> {
    let i = image::load_from_memory(bytes).map_err(|e| e.to_string())?.into_rgba8();
    let (mut w, mut h) = i.dimensions();
    let mips = 1 + w.max(h).ilog2();
    let t = texture(dev, w, h, 1, mips, if colour { TextureFormat::Rgba8UnormSrgb } else { TextureFormat::Rgba8Unorm }, TextureUsages::empty());
    let light: Vec<f32> = (0..256).map(|v| { let v = v as f32 / 255.0; if !colour { v } else if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }).collect();
    let back: Vec<u8> = (0..4097).map(|v| { let v = v as f32 / 4096.0; ((if !colour { v } else if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }) * 255.0 + 0.5) as u8 }).collect();
    let mut a = i.into_raw();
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
