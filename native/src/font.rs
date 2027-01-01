//! Fonts and icons as one file for `bob.Fonts.read`: the same bytes in the same places as web/font.js makes, here from the fonts of Windows or from files beside the game.
//! Asked for in the same words: `system-ui`, `Georgia, 600 Inter`, or as the page writes it, {"font": ["Georgia", {"name": "Orbitron", "url": "orbitron.ttf"}], "also": "αβγ", "icons": ["skull.png"], "styles": 1}.
use rustybuzz::ttf_parser::{self, GlyphId, OutlineBuilder};
use serde_json::Value;
use std::sync::atomic::{AtomicUsize, Ordering};

const EM: usize = 48;
const SPREAD: usize = 8;
const MIPS: usize = 4;
const SIZE: usize = 1024;
/// Drawn twice as large as it is kept, so that corners stay corners.
const K: usize = 2;
const BIG: f32 = (EM * K) as f32;

#[derive(Default, Clone)]
struct Letter { code: u32, wide: f32, left: f32, top: f32, w: usize, h: usize, x: usize, y: usize, sheet: usize, dots: Vec<u8> }
#[derive(Default)]
struct Face { all: Vec<Letter>, pairs: Vec<(u32, f32)>, up: f32, down: f32 }
struct Icon { name: String, w: usize, h: usize, x: usize, y: usize, sheet: usize, dots: Vec<u8> }

/// Lines of a letter, as its font gives them, in dots.
struct Pen { k: f32, slant: f32, at: (f32, f32), first: (f32, f32), lines: Vec<[(f32, f32); 2]> }
impl Pen {
    fn put(&self, x: f32, y: f32) -> (f32, f32) { (x * self.k + y * self.k * self.slant, -y * self.k) }
    fn to(&mut self, p: (f32, f32)) { if p != self.at { self.lines.push([self.at, p]); self.at = p; } }
}
impl OutlineBuilder for Pen {
    fn move_to(&mut self, x: f32, y: f32) { self.at = self.put(x, y); self.first = self.at; }
    fn line_to(&mut self, x: f32, y: f32) { let p = self.put(x, y); self.to(p); }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        let (s, c, e) = (self.at, self.put(a, b), self.put(x, y));
        for i in 1..=16 { let t = i as f32 / 16.0; let u = 1.0 - t; self.to((u * u * s.0 + 2.0 * u * t * c.0 + t * t * e.0, u * u * s.1 + 2.0 * u * t * c.1 + t * t * e.1)); }
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        let (s, p, q, e) = (self.at, self.put(a, b), self.put(c, d), self.put(x, y));
        for i in 1..=24 { let t = i as f32 / 24.0; let u = 1.0 - t; let f = |s: f32, p: f32, q: f32, e: f32| u * u * u * s + 3.0 * u * u * t * p + 3.0 * u * t * t * q + t * t * t * e; self.to((f(s.0, p.0, q.0, e.0), f(s.1, p.1, q.1, e.1))); }
    }
    fn close(&mut self) { let p = self.first; self.to(p); }
}

fn letter(f: &ttf_parser::Face, g: GlyphId, code: u32, slant: f32, bold: f32) -> Letter {
    let k = BIG / f.units_per_em() as f32;
    let wide = f.glyph_hor_advance(g).unwrap_or(0) as f32 * k / BIG;
    let mut pen = Pen { k, slant, at: (0.0, 0.0), first: (0.0, 0.0), lines: vec![] };
    if code == 32 || f.outline_glyph(g, &mut pen).is_none() || pen.lines.is_empty() { return Letter { code, wide, ..Default::default() }; }
    let (mut a, mut b) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
    for p in pen.lines.iter().flatten() { a = (a.0.min(p.0), a.1.min(p.1)); b = (b.0.max(p.0), b.1.max(p.1)); }
    let (pad, k) = ((SPREAD * K + K) as f32 + bold, K as f32);
    let (left, top) = (((a.0 - pad) / k).floor() * k, ((a.1 - pad) / k).floor() * k);
    let most = BIG as usize * 3;
    let (w, h) = (((((b.0 + pad - left) / k).ceil() * k) as usize).min(most), ((((b.1 + pad - top) / k).ceil() * k) as usize).min(most));
    let mut r = ab_glyph_rasterizer::Rasterizer::new(w, h);
    let at = |p: (f32, f32)| ab_glyph_rasterizer::point((p.0 - left).clamp(0.0, w as f32), (p.1 - top).clamp(0.0, h as f32));
    for l in &pen.lines { r.draw_line(at(l[0]), at(l[1])); }
    let mut cover = vec![0f32; w * h];
    r.for_each_pixel(|i, a| if let Some(c) = cover.get_mut(i) { *c = a.clamp(0.0, 1.0) });
    Letter { code, wide, left: left / BIG, top: top / BIG, w: w / K, h: h / K, dots: away(&cover, w, h, bold as f64), ..Default::default() }
}
/// How far each dot is from the edge of what was drawn, 255 inside to 0 outside, from a picture K times as large. Exact between dots by way of how much of an edge dot is covered.
fn away(cover: &[f32], w: usize, h: usize, bold: f64) -> Vec<u8> {
    let side = |f: &dyn Fn(f64) -> f64| { let mut d: Vec<f64> = cover.iter().map(|&a| f(a as f64)).collect(); field(&mut d, w, h); d };
    // the painter's sums are not quite 0 or 1 where a letter is quite empty or full
    let outside = side(&|a| if a > 0.998 { 0.0 } else if a < 0.002 { 1e20 } else { (0.5 - a).max(0.0).powi(2) });
    let inside = side(&|a| if a < 0.002 { 0.0 } else if a > 0.998 { 1e20 } else { (a - 0.5).max(0.0).powi(2) });
    let mut o = Vec::with_capacity(w * h / K / K);
    for y in 0..h / K { for x in 0..w / K {
        let mut s = 0.0;
        for b in 0..K { for a in 0..K { let i = (y * K + b) * w + x * K + a; s += inside[i].sqrt() - outside[i].sqrt() + bold; } }
        o.push((127.5 + s / (K * K) as f64 / (SPREAD * K) as f64 * 127.5).round().clamp(0.0, 255.0) as u8);
    } }
    o
}
/// The least of (x - q)² + value(q) along every column, then every row, by the lower rim of all those parabolas.
fn field(d: &mut [f64], w: usize, h: usize) {
    let long = w.max(h);
    let (mut v, mut z, mut g) = (vec![0usize; long], vec![0f64; long + 1], vec![0f64; long]);
    let mut pass = |from: usize, step: usize, m: usize| {
        for q in 0..m { g[q] = d[from + q * step]; }
        let mut k = 0isize;
        (v[0], z[0], z[1]) = (0, -1e20, 1e20);
        for q in 1..m {
            let mut s;
            loop {
                let r = v[k as usize];
                s = (g[q] - g[r] + (q * q) as f64 - (r * r) as f64) / (q - r) as f64 / 2.0;
                if s > z[k as usize] { break; }
                k -= 1;
                if k < 0 { break; }
            }
            k += 1;
            (v[k as usize], z[k as usize], z[k as usize + 1]) = (q, s, 1e20);
        }
        let mut k = 0;
        for q in 0..m { while z[k + 1] < q as f64 { k += 1; } let r = v[k]; d[from + q * step] = g[r] + (q as f64 - r as f64).powi(2); }
    };
    for x in 0..w { pass(x, w, h); }
    for y in 0..h { pass(y * w, 1, w); }
}

/// One font as it is used: its file, and what has to be done to it that it does not have itself.
struct Source { bytes: std::sync::Arc<dyn AsRef<[u8]> + Send + Sync>, index: u32, weight: f32, slant: f32, bold: f32 }
struct Shelf { db: fontdb::Database, windows: bool }
impl Shelf {
    fn windows(&mut self) { if !self.windows { self.db.load_system_fonts(); self.windows = true; } }
    fn source(&self, id: fontdb::ID, weight: u16, italic: bool) -> Option<Source> {
        let i = self.db.face(id)?;
        let bytes: std::sync::Arc<dyn AsRef<[u8]> + Send + Sync> = match &i.source {
            fontdb::Source::Binary(b) => b.clone(),
            fontdb::Source::File(p) => std::sync::Arc::new(std::fs::read(p).ok()?),
            fontdb::Source::SharedFile(_, b) => b.clone(),
        };
        let varies = ttf_parser::Face::parse((*bytes).as_ref(), i.index).ok()?.variation_axes().into_iter().any(|a| a.tag == ttf_parser::Tag::from_bytes(b"wght"));
        // what a browser does for a font without a slanted or a bold kind
        Some(Source { bytes, index: i.index, weight: weight as f32, slant: if italic && i.style == fontdb::Style::Normal { 0.25 } else { 0.0 }, bold: if weight >= 600 && i.weight.0 < 600 && !varies { BIG / 64.0 } else { 0.0 } })
    }
    fn find(&mut self, family: &str, weight: u16, italic: bool) -> Option<Source> {
        self.windows();
        let family = match family { "system-ui" | "ui-sans-serif" => "Segoe UI", "sans-serif" => "Arial", "serif" | "ui-serif" => "Times New Roman", "monospace" | "ui-monospace" => "Consolas", f => f };
        let id = self.db.query(&fontdb::Query { families: &[fontdb::Family::Name(family)], weight: fontdb::Weight(weight), stretch: fontdb::Stretch::Normal, style: if italic { fontdb::Style::Italic } else { fontdb::Style::Normal } })?;
        self.source(id, weight, italic)
    }
}
fn opened(s: &Source) -> Result<rustybuzz::Face<'_>, String> {
    let mut f = rustybuzz::Face::from_slice((*s.bytes).as_ref(), s.index).ok_or("not a font (ttf or otf; woff2 is only for the page)")?;
    f.set_variations(&[rustybuzz::Variation { tag: ttf_parser::Tag::from_bytes(b"wght"), value: s.weight }]);
    Ok(f)
}

/// Does a list on all of the processor, each in its place.
fn spread<A: Sync, B: Send>(all: &[A], f: impl Fn(&A) -> B + Sync) -> Vec<B> {
    let (next, done) = (AtomicUsize::new(0), std::sync::Mutex::new(Vec::with_capacity(all.len())));
    let n = std::thread::available_parallelism().map_or(4, |n| n.get().saturating_sub(1).clamp(1, 16));
    std::thread::scope(|s| for _ in 0..n { s.spawn(|| { let mut mine = vec![]; loop { let i = next.fetch_add(1, Ordering::Relaxed); let Some(a) = all.get(i) else { break }; mine.push((i, f(a))); } done.lock().unwrap().extend(mine); }); });
    let mut o = done.into_inner().unwrap();
    o.sort_by_key(|q| q.0);
    o.into_iter().map(|q| q.1).collect()
}

/// wish: as described above. number: how many were made before. Returns its name, `font/0`, and its bytes.
pub fn font(wish: &str, number: usize, base: &str) -> Result<(String, Vec<u8>), String> {
    let begun = std::time::Instant::now();
    let wish: Value = if wish.trim_start().starts_with('{') { serde_json::from_str(wish).map_err(|e| format!("--font: {e}"))? } else { serde_json::json!({ "font": wish.split(',').map(str::trim).collect::<Vec<_>>() }) };
    let many = |v: &Value| match v { Value::Array(a) => a.clone(), Value::Null => vec![], v => vec![v.clone()] };
    let mut letters: Vec<u32> = (32..127).chain(161..256).filter(|c| *c != 0xad).chain("–—‘’“”„•…€™←↑→↓×✓✕★♥●■▲▼◆".chars().chain(wish["also"].as_str().unwrap_or("").chars().filter(|c| !c.is_whitespace())).map(|c| c as u32)).collect();
    letters.sort_unstable();
    letters.dedup();
    let styles = wish["styles"].as_u64().unwrap_or(4) as usize;
    let names = if wish["font"].is_null() { vec!["system-ui".into()] } else { many(&wish["font"]) };
    let mut shelf = Shelf { db: fontdb::Database::new(), windows: false };
    let mut sources: Vec<Option<Source>> = vec![];
    for one in &names {
        let name = one.as_str().or(one["name"].as_str()).ok_or("a font wants a name")?.trim();
        let (weight, family) = match name.split_once(' ') { Some((w, f)) if w.len() == 3 && w.parse::<u16>().is_ok() => (w.parse().unwrap(), f.trim()), _ => (400u16, name) };
        let own = match one["url"].as_str() {
            Some(u) => { let b = std::fs::read(format!("{base}{u}")).map_err(|e| format!("{base}{u}: {e}"))?; Some(shelf.db.load_font_source(fontdb::Source::Binary(std::sync::Arc::new(b))).first().copied().ok_or(format!("{u} is not a font (ttf or otf; woff2 is only for the page)"))?) }
            None => None,
        };
        for k in 0..4 {
            let (w, italic) = (if k & 1 != 0 { (weight + 300).clamp(700, 900) } else { weight }, k & 2 != 0);
            sources.push(if k >= styles { None } else { Some(match own { Some(id) => shelf.source(id, w, italic), None => shelf.find(family, w, italic).or_else(|| { if k == 0 { eprintln!("Windows has no font {family}: Segoe UI in its place"); } shelf.find("system-ui", w, italic) }) }.ok_or(format!("no font {family}"))?) });
        }
    }
    // letters a font does not have come out of these, as in a browser
    let spare: Vec<Source> = if own_all(&sources, &letters) { vec![] } else { ["Segoe UI", "Segoe UI Symbol", "Arial", "Microsoft YaHei", "Yu Gothic", "Malgun Gothic"].iter().filter_map(|n| shelf.find(n, 400, false)).collect() };
    let mut faces: Vec<Face> = sources.iter().map(|s| { let Some(s) = s else { return Ok(Face::default()) }; let f = opened(s)?; let k = 1.0 / f.units_per_em() as f32; Ok(Face { up: f.ascender() as f32 * k, down: -f.descender() as f32 * k, ..Default::default() }) }).collect::<Result<_, String>>()?;
    enum Part { Letter(usize, u32), Pairs(usize, u32) }
    enum Made { Letter(usize, Letter), Pairs(usize, Vec<(u32, f32)>) }
    let parts: Vec<Part> = sources.iter().enumerate().filter(|s| s.1.is_some()).flat_map(|(i, _)| letters.iter().map(move |&c| Part::Letter(i, c)).chain((33..127).map(move |a| Part::Pairs(i, a)))).collect();
    let open: Vec<Option<rustybuzz::Face>> = sources.iter().map(|s| s.as_ref().map(opened).transpose()).collect::<Result<_, _>>()?;
    let spares: Vec<rustybuzz::Face> = spare.iter().map(opened).collect::<Result<_, _>>()?;
    for m in spread(&parts, |p| match *p {
        Part::Letter(i, code) => {
            let (f, s, c) = (open[i].as_ref().unwrap(), sources[i].as_ref().unwrap(), char::from_u32(code).unwrap_or(' '));
            let (f, g) = std::iter::once(f).chain(&spares).find_map(|f| f.glyph_index(c).map(|g| (f, g))).unwrap_or((f, GlyphId(0)));
            Made::Letter(i, letter(f, g, code, s.slant, s.bold))
        }
        Part::Pairs(i, a) => {
            let f = open[i].as_ref().unwrap();
            let long = |t: &str| { let mut b = rustybuzz::UnicodeBuffer::new(); b.push_str(t); b.guess_segment_properties(); rustybuzz::shape(f, &[], b).glyph_positions().iter().map(|p| p.x_advance).sum::<i32>() as f32 / f.units_per_em() as f32 };
            let one = |c: u32| f.glyph_index(char::from_u32(c).unwrap()).and_then(|g| f.glyph_hor_advance(g)).map(|w| w as f32 / f.units_per_em() as f32);
            let Some(wide) = one(a) else { return Made::Pairs(i, vec![]) };
            Made::Pairs(i, (33..127).filter_map(|b| { let k = long(&String::from_iter([char::from_u32(a)?, char::from_u32(b)?])) - wide - one(b)?; (k.abs() > 0.004).then_some((a << 16 | b, k)) }).collect())
        }
    }) { match m { Made::Letter(i, l) => faces[i].all.push(l), Made::Pairs(i, p) => faces[i].pairs.extend(p) } }

    // the tallest first, in rows, sheet upon sheet
    let mut order: Vec<(usize, usize)> = faces.iter().enumerate().flat_map(|(i, f)| f.all.iter().enumerate().filter(|g| g.1.w > 0).map(move |g| (i, g.0))).collect();
    order.sort_by_key(|&(f, g)| std::cmp::Reverse(faces[f].all[g].h));
    let (mut x, mut y, mut row, mut sheet) = (0, 0, 0, 0);
    for &(f, g) in &order {
        let g = &mut faces[f].all[g];
        if x + g.w > SIZE { x = 0; y += row; row = 0; }
        if y + g.h > SIZE { (x, y, row) = (0, 0, 0); sheet += 1; }
        (g.x, g.y, g.sheet) = (x, y, sheet);
        x += g.w;
        row = row.max(g.h);
    }
    let sheets = sheet + 1;
    let mut first = vec![0u8; SIZE * SIZE * sheets];
    for &(f, g) in &order { let g = &faces[f].all[g]; for r in 0..g.h { let to = (g.sheet * SIZE + g.y + r) * SIZE + g.x; first[to..to + g.w].copy_from_slice(&g.dots[r * g.w..(r + 1) * g.w]); } }
    let pictures = smaller(first, SIZE, sheets, 1);
    let mut signs = many(&wish["icons"]).iter().map(|i| icon(i, base)).collect::<Result<Vec<_>, _>>()?;
    let (size2, sheets2, pictures2) = if signs.is_empty() { (1, 1, vec![vec![0u8; 4]]) } else { stand(&mut signs) };

    if std::env::var("BOB_TELL").is_ok() {
        let f = &faces[0];
        eprintln!("font/{number}: {} ms, {sheets} sheets, up {} down {}, {} letters, {} pairs", begun.elapsed().as_millis(), f.up, f.down, f.all.len(), f.pairs.len());
        for g in f.all.iter().filter(|g| [65, 103, 0x2605, 8212].contains(&g.code)) { eprintln!("  {} {:.4} {:.4} {:.4} {:.4} {:.4}", g.code, g.wide, g.left, g.top, g.w as f32 / EM as f32, g.h as f32 / EM as f32); }
    }
    // 16 numbers of head, the name, then for each face 4 numbers, its letters of 10, its pairs of 2; icons of 16; the pictures last
    let file = format!("font/{number}");
    let start = 80 + faces.iter().map(|f| 16 + f.all.len() * 40 + f.pairs.len() * 8).sum::<usize>() + signs.len() * 64;
    let long = start + pictures.iter().map(Vec::len).sum::<usize>();
    let mut o: Vec<u8> = Vec::with_capacity(long + pictures2.iter().map(Vec::len).sum::<usize>());
    fn u(o: &mut Vec<u8>, v: &[usize]) { for v in v { o.extend((*v as u32).to_le_bytes()); } }
    fn f(o: &mut Vec<u8>, v: &[f32]) { for v in v { o.extend(v.to_le_bytes()); } }
    fn word(o: &mut Vec<u8>, t: &str, n: usize) { let mut b = t.as_bytes().to_vec(); b.resize(n, b' '); o.extend(b); }
    u(&mut o, &[0x46424f42, SIZE, MIPS, sheets, faces.len(), start]);
    f(&mut o, &[SPREAD as f32 / EM as f32]);
    u(&mut o, &[signs.len(), size2, sheets2, pictures2.len(), long, 0, 0, 0, 0]);
    word(&mut o, &file, 16);
    let (em, size) = (EM as f32, SIZE as f32);
    for q in &faces {
        f(&mut o, &[q.up, q.down]);
        u(&mut o, &[q.all.len(), q.pairs.len()]);
        for g in &q.all { u(&mut o, &[g.code as usize]); f(&mut o, &[g.wide, g.left, g.top, g.w as f32 / em, g.h as f32 / em, g.x as f32 / size + g.sheet as f32, g.y as f32 / size, g.w as f32 / size, g.h as f32 / size]); }
        for p in &q.pairs { u(&mut o, &[p.0 as usize]); f(&mut o, &[p.1]); }
    }
    let size = size2 as f32;
    for g in &signs {
        word(&mut o, &g.name, 32);
        let (w, h) = (g.w as f32, g.h as f32);
        f(&mut o, &[w / h, g.x as f32 / size + g.sheet as f32, g.y as f32 / size, w / size, h / size, w, h, 0.0]);
    }
    for p in pictures.iter().chain(&pictures2) { o.extend(p); }
    Ok((file, o))
}
fn own_all(sources: &[Option<Source>], letters: &[u32]) -> bool { sources.iter().flatten().all(|s| opened(s).is_ok_and(|f| letters.iter().all(|&c| char::from_u32(c).is_some_and(|c| f.glyph_index(c).is_some())))) }
/// A picture of `sheets` squares one under the other, with its three smaller copies, `of` bytes a dot.
fn smaller(first: Vec<u8>, size: usize, sheets: usize, of: usize) -> Vec<Vec<u8>> {
    let mut all = vec![first];
    for m in 1..MIPS {
        let (a, w) = (&all[m - 1], size >> m);
        let mut o = Vec::with_capacity(w * w * sheets * of);
        for r in 0..w * sheets { for c in 0..w { for j in 0..of { let k = (r * w * 2 + c) * 2 * of + j; o.push(((a[k] as u32 + a[k + of] as u32 + a[k + w * 2 * of] as u32 + a[k + w * 2 * of + of] as u32 + 2) >> 2) as u8); } } }
        all.push(o);
    }
    all
}
/// Icons in rows on sheets, eight dots apart, so that smaller copies do not run together.
fn stand(list: &mut [Icon]) -> (usize, usize, Vec<Vec<u8>>) {
    let gap = 8;
    let size = if list.iter().all(|g| g.w.max(g.h) + gap <= 256) && list.iter().map(|g| (g.w + gap) * (g.h + gap)).sum::<usize>() < 180_000 { 512 } else { 1024 };
    let mut order: Vec<usize> = (0..list.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(list[i].h));
    let (mut x, mut y, mut row, mut sheet) = (0, 0, 0, 0);
    for i in order {
        let g = &mut list[i];
        if x + g.w + gap > size { x = 0; y += row; row = 0; }
        if y + g.h + gap > size { (x, y, row) = (0, 0, 0); sheet += 1; }
        (g.x, g.y, g.sheet) = (x + gap / 2, y + gap / 2, sheet);
        x += g.w + gap;
        row = row.max(g.h + gap);
    }
    let mut first = vec![0u8; size * size * 4 * (sheet + 1)];
    for g in list.iter() { for r in 0..g.h { let to = ((g.sheet * size + g.y + r) * size + g.x) * 4; first[to..to + g.w * 4].copy_from_slice(&g.dots[r * g.w * 4..(r + 1) * g.w * 4]); } }
    (size, sheet + 1, smaller(first, size, sheet + 1, 4))
}
/// One picture, png, jpeg or svg. Its colours come out times their cover, or its edges would darken.
fn icon(one: &Value, base: &str) -> Result<Icon, String> {
    let url = one.as_str().or(one["url"].as_str()).ok_or("an icon wants a file")?;
    let name = one["name"].as_str().unwrap_or_else(|| { let n = url.rsplit('/').next().unwrap(); n.rsplit_once('.').map_or(n, |q| q.0) }).to_string();
    let bytes = if let Some((_, rest)) = url.strip_prefix("data:").and_then(|u| u.split_once(',')) { plain(rest) } else { std::fs::read(format!("{base}{url}")).map_err(|e| format!("{base}{url}: {e}"))? };
    let bad = |e: String| format!("cannot read the icon {name}: {e}");
    let fit = |w: f32, h: f32| { let k = (512.0 / w.max(h)).min(1.0); (((w * k).round() as u32).max(1), ((h * k).round() as u32).max(1)) };
    let (w, h, dots) = if let Ok(i) = image::load_from_memory(&bytes) {
        let (w, h) = fit(i.width() as f32, i.height() as f32);
        let mut i = i.into_rgba8();
        for p in i.pixels_mut() { let a = p[3] as f32 / 255.0; for j in 0..3 { p[j] = (p[j] as f32 * a).round() as u8; } }
        if (w, h) != i.dimensions() { i = image::imageops::resize(&i, w, h, image::imageops::FilterType::Triangle); }
        (w, h, i.into_raw())
    } else {
        let t = resvg::usvg::Tree::from_data(&bytes, &Default::default()).map_err(|e| bad(e.to_string()))?;
        let (w, h) = fit(t.size().width(), t.size().height());
        let mut p = resvg::tiny_skia::Pixmap::new(w, h).ok_or(bad("it has no size".into()))?;
        resvg::render(&t, resvg::tiny_skia::Transform::from_scale(w as f32 / t.size().width(), h as f32 / t.size().height()), &mut p.as_mut());
        (w, h, p.take())
    };
    let mut end = name.len().min(32);
    while !name.is_char_boundary(end) { end -= 1; }
    Ok(Icon { name: name[..end].into(), w: w as usize, h: h as usize, x: 0, y: 0, sheet: 0, dots })
}
/// %23 and the like as the bytes they stand for.
fn plain(t: &str) -> Vec<u8> {
    let (b, mut o, mut i) = (t.as_bytes(), vec![], 0);
    while i < b.len() {
        match (b[i], b.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok())) { (b'%', Some(v)) => { o.push(v); i += 3; } (c, _) => { o.push(c); i += 1; } }
    }
    o
}
