//! Everything that is on the graphics card, and what plays the commands: web/bob.js, for Windows. It decides nothing either.
use crate::{files, program::Program};
use serde_json::Value;
use wgpu::*;

pub struct Card {
    pub dev: Device,
    pub queue: Queue,
    s: Shape,
    buffers: Vec<Buffer>,
    files: files::Files,
    around: Option<TextureView>,
    format: TextureFormat,
    /// what pictures from other cameras are drawn by way of, by the names of those
    sides: std::collections::HashMap<String, (Set, Texture)>,
    fitted: Option<(RenderPipeline, Sampler)>,
    /// the card was taken away: everything is to be made again
    pub lost: std::sync::Arc<std::sync::atomic::AtomicBool>,
    volumes: Vec<Texture>,
    volume_views: Vec<TextureView>,
    samplers: [(&'static str, Sampler); 6],
    pipes: Vec<Pipe>,
    /// which slots each program leaves empty, bound to `nothing`
    empty: Vec<Vec<u32>>,
    nothing: Buffer,
    set: Option<Set>,
    size: (u32, u32),
    timing: Option<Timing>,
    pub times: [f64; 12],
    /// milliseconds in all: writing buffers, recording, closing the list, handing it over, looking after what is done
    pub parts: [f64; 5],
    hands: rayon::ThreadPool,
    /// what the game writes its numbers in, and which it wrote in last
    pages: Vec<Read>,
    /// when each page was last handed over
    gone: Vec<Option<SubmissionIndex>>,
    turn: Vec<u64>,
    frames: u64,
    /// milliseconds the last frame waited for the card
    pub waited: f64,
    page: usize,
    /// numbers a list may have: every buffer filled once, and some to spare
    most: usize,
}
enum Pipe { Draw(RenderPipeline), Work(ComputePipeline) }
struct Set { screens: Vec<Texture>, views: Vec<TextureView>, groups: Vec<Option<BindGroup>>, levels: std::collections::HashMap<(u32, u32, u32), TextureView> }
struct Timing { set: QuerySet, buf: Buffer, reads: Vec<Read>, period: f64 }
/// state: 0 lies idle, 1 the card has it, 2 it is ours to read or to write in
struct Read { buf: Buffer, state: std::sync::Arc<std::sync::atomic::AtomicU8> }
/// Memory the card copies out of by itself. Numbers are written in it once and for all: handed to wgpu they would be copied once more, into a buffer made for that.
pub struct Page<'a>(BufferViewMut<'a>);
impl Page<'_> { pub fn numbers(&mut self) -> &mut [f32] { let b = &mut self.0[..]; unsafe { std::slice::from_raw_parts_mut(b.as_mut_ptr() as *mut f32, b.len() / 4) } } }

/// The scene's text, read once.
struct Shape {
    text: Value, marks: bool, corners: bool, bends: bool, air: usize, effects: usize, echo: usize, wall: usize, roles: Vec<String>, sheer: Vec<u64>, levelled: Vec<u64>, holes: Vec<u64>,
    screens: Vec<Screen>, glow: TextureFormat,
}
struct Screen { format: TextureFormat, size: i64, count: u32, layers: u32, mips: u32 }

fn num(v: &Value) -> i64 { v.as_i64().unwrap_or(0) }
fn list(v: &Value) -> &[Value] { v.as_array().map_or(&[], |a| a) }
fn nums(v: &Value) -> Vec<u64> { list(v).iter().map(|q| num(q) as u64).collect() }
pub fn format_of(name: &str) -> TextureFormat {
    use TextureFormat::*;
    match name {
        "rgba16float" | "with-alpha" => Rgba16Float, "rg16float" => Rg16Float, "r16float" => R16Float, "depth32float" => Depth32Float, "r8unorm" => R8Unorm, "rgba8unorm" => Rgba8Unorm, "rgba8unorm-srgb" => Rgba8UnormSrgb,
        "bc1-rgba-unorm" => Bc1RgbaUnorm, "bc1-rgba-unorm-srgb" => Bc1RgbaUnormSrgb, "bc3-rgba-unorm" => Bc3RgbaUnorm, "bc3-rgba-unorm-srgb" => Bc3RgbaUnormSrgb, "bc4-r-unorm" => Bc4RUnorm, "bc5-rg-unorm" => Bc5RgUnorm,
        "bc7-rgba-unorm" => Bc7RgbaUnorm, "bc7-rgba-unorm-srgb" => Bc7RgbaUnormSrgb, "rgba32float" => Rgba32Float, "r32float" => R32Float,
        other => panic!("no format called {other}"),
    }
}

const ZERO_ONE: BlendComponent = BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::One, operation: BlendOperation::Add };
const ONE: BlendComponent = BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::One, operation: BlendOperation::Add };
const MOST: BlendComponent = BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::One, operation: BlendOperation::Max };
const OVER: BlendComponent = BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::OneMinusSrcAlpha, operation: BlendOperation::Add };
const FADE: BlendComponent = BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::OneMinusSrc, operation: BlendOperation::Add };

const fn at(shader_location: u32, offset: u64, format: VertexFormat) -> VertexAttribute { VertexAttribute { shader_location, offset, format } }
use VertexFormat::{Float16x2, Float32, Float32x2, Float32x4, Uint32, Uint8x4, Unorm8x4};
type Stream = Option<(u64, VertexStepMode, &'static [VertexAttribute])>;
const CORNERS: Stream = Some((32, VertexStepMode::Vertex, &[at(0, 0, Float32x4), at(1, 16, Float32x4)]));
const COPIES: Stream = Some((48, VertexStepMode::Instance, &[at(2, 0, Float32x4), at(3, 16, Float32x4), at(4, 32, Float32x4)]));
const FADES: Stream = Some((4, VertexStepMode::Instance, &[at(5, 0, Float32)]));
const TIES: Stream = Some((8, VertexStepMode::Vertex, &[at(6, 0, Uint8x4), at(7, 4, Unorm8x4)]));
const EIGHT: Stream = Some((16, VertexStepMode::Vertex, &[at(6, 0, Uint8x4), at(7, 4, Unorm8x4), at(14, 8, Uint8x4), at(15, 12, Unorm8x4)]));
const MOVES: Stream = Some((16, VertexStepMode::Instance, &[at(8, 0, Float32x4)]));
const WRAPS: Stream = Some((16, VertexStepMode::Vertex, &[at(9, 0, Float32x2), at(10, 8, Unorm8x4), at(11, 12, Float16x2)]));
const PULLS: Stream = Some((4, VertexStepMode::Vertex, &[at(12, 0, Uint32)]));
const OVERS: Stream = Some((16, VertexStepMode::Instance, &[at(13, 0, Float32x4)]));

impl Shape {
    fn read(text: Value, glow: TextureFormat) -> Shape {
        let screens = list(&text["screens"]).iter().map(|q| {
            let name = q[0].as_str().unwrap_or("");
            // half the size where nothing needs the fourth number
            Screen { format: if name == "rgba16float" { glow } else { format_of(name) }, size: num(&q[1]), count: num(&q[2]) as u32, layers: q.get(3).map_or(1, num) as u32, mips: q.get(4).map_or(1, num) as u32 }
        }).collect();
        let n = |k: &str| num(&text[k]) as usize;
        Shape {
            marks: text["marks"].as_bool().unwrap_or(false), corners: text["corners"].as_bool().unwrap_or(false), bends: text["bends"].as_bool().unwrap_or(false), air: n("air"), effects: n("effects"), echo: n("echo"), wall: n("wall"),
            roles: list(&text["roles"]).iter().map(|r| r.as_str().unwrap_or("").to_string()).collect(), sheer: nums(&text["sheer"]), levelled: nums(&text["levelled"]), holes: nums(&text["holes"]), screens, glow, text,
        }
    }
    /// Is the depth picture read after the main pass?
    fn deep(&self) -> bool { self.corners || self.air > 0 || self.effects > 0 || self.echo > 0 || self.marks }
    fn streams(&self, from: &[Stream], k: usize) -> Vec<Stream> {
        let bits = self.sheer[k];
        if bits < 8 { return from.to_vec(); }
        let mut o = from.to_vec();
        o.resize(5, None);
        if bits & 64 != 0 { o[3] = EIGHT; }
        o.push(if bits & 8 != 0 { WRAPS } else { None });
        o.push(if bits & 16 != 0 { PULLS } else { None });
        o.push(if bits & 32 != 0 { OVERS } else { None });
        while o.last().is_some_and(|q| q.is_none()) { o.pop(); }
        o
    }
}

impl Card {
    pub fn new(adapter: &Adapter, p: &Program, base: &str, format: TextureFormat) -> Result<Card, String> {
        let want = Features::TIMESTAMP_QUERY | Features::TEXTURE_COMPRESSION_BC | Features::RG11B10UFLOAT_RENDERABLE | Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES | Features::FLOAT32_FILTERABLE;
        let have = adapter.features() & want;
        let (dev, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor { label: None, required_features: have, required_limits: adapter.limits(), memory_hints: MemoryHints::Performance }, None)).map_err(|e| e.to_string())?;
        let lost = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (gone, quiet) = (lost.clone(), lost.clone());
        // a new driver, or a laptop that went to sleep
        dev.set_device_lost_callback(move |_, _| gone.store(true, std::sync::atomic::Ordering::Relaxed));
        dev.on_uncaptured_error(Box::new(move |e| if !quiet.load(std::sync::atomic::Ordering::Relaxed) { eprintln!("GPU: {e}") }));
        let s = Shape::read(p.text()?, if have.contains(Features::RG11B10UFLOAT_RENDERABLE) { TextureFormat::Rg11b10Ufloat } else { TextureFormat::Rgba16Float });
        let buffers = list(&s.text["buffers"]).iter().map(|q| {
            let usage = q[1].as_str().unwrap_or("").split('+').fold(BufferUsages::COPY_DST, |u, n| u | match n { "uniform" => BufferUsages::UNIFORM, "storage" => BufferUsages::STORAGE, "vertex" => BufferUsages::VERTEX, "index" => BufferUsages::INDEX, "indirect" => BufferUsages::INDIRECT, o => panic!("no use called {o}") });
            dev.create_buffer(&BufferDescriptor { label: None, size: (num(&q[0]) as u64).max(4).next_multiple_of(4), usage, mapped_at_creation: false })
        }).collect();
        let most = list(&s.text["buffers"]).iter().map(|q| num(&q[0]) as usize / 4).sum::<usize>() * 5 / 4 + (1 << 20);
        let nothing = dev.create_buffer(&BufferDescriptor { label: None, size: 16, usage: BufferUsages::VERTEX, mapped_at_creation: false });
        let files = files::load_all(&dev, &queue, list(&s.text["files"]), base, &p.made)?;
        let around = match &s.text["around"] {
            Value::Null => None,
            q => {
                let name = q[0].as_str().unwrap_or("");
                let read = if p.made.contains_key(name) { vec![] } else { crate::disk::read(&format!("{base}{name}"))? };
                Some(crate::around::load(&dev, &queue, p.made.get(name).unwrap_or(&read), num(&q[1]) as u32, num(&q[2]) as u32, list(&q[3])).map_err(|e| format!("{name}: {e}"))?)
            }
        };
        let volumes: Vec<Texture> = list(&s.text["volumes"]).iter().map(|q| {
            let deep = q.get(2).map_or(0, num) as u32;
            dev.create_texture(&TextureDescriptor {
                label: None, size: Extent3d { width: num(&q[0]) as u32, height: num(&q[1]) as u32, depth_or_array_layers: deep.max(1) }, mip_level_count: 1, sample_count: 1, dimension: if deep > 0 { TextureDimension::D3 } else { TextureDimension::D2 },
                format: q.get(3).and_then(|f| f.as_str()).map_or(TextureFormat::Rgba16Float, format_of), usage: TextureUsages::TEXTURE_BINDING | TextureUsages::STORAGE_BINDING | TextureUsages::COPY_DST | TextureUsages::COPY_SRC, view_formats: &[],
            })
        }).collect();
        let volume_views = volumes.iter().map(|t| t.create_view(&Default::default())).collect();
        let sampler = |u, v, mips, compare, fine| dev.create_sampler(&SamplerDescriptor { address_mode_u: u, address_mode_v: v, address_mode_w: u, mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, mipmap_filter: mips, compare, anisotropy_clamp: fine, ..Default::default() });
        use AddressMode::{ClampToEdge as C, Repeat as R};
        let samplers = [
            ("compare", sampler(C, C, FilterMode::Nearest, Some(CompareFunction::Less), 1)), ("smooth", sampler(R, R, FilterMode::Linear, None, 8)), ("wrap", sampler(R, C, FilterMode::Nearest, None, 1)),
            ("tile", sampler(R, R, FilterMode::Nearest, None, 1)), ("edge", sampler(C, C, FilterMode::Nearest, None, 1)), ("mips", sampler(C, C, FilterMode::Linear, None, 1)),
        ];
        // each program on a thread of its own: turning them into the card's language is most of the wait
        let codes = list(&s.text["shaders"]);
        let next = std::sync::atomic::AtomicUsize::new(0);
        let made: std::sync::Mutex<Vec<Option<(Pipe, Vec<u32>)>>> = std::sync::Mutex::new((0..codes.len()).map(|_| None).collect());
        std::thread::scope(|scope| {
            for _ in 0..std::thread::available_parallelism().map_or(4, |n| if tells() { 1 } else { n.get().saturating_sub(2).clamp(1, 12) }) {
                // the card's compiler wants a deep stack for the sky
                std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(scope, || loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= codes.len() { break; }
                    let q = pipe(&dev, &s, i, codes[i].as_str().unwrap_or(""), format);
                    made.lock().unwrap()[i] = Some(q);
                }).expect("a thread");
            }
        });
        let (mut pipes, mut empty) = (vec![], vec![]);
        for q in made.into_inner().unwrap() { let (a, b) = q.ok_or("a program was not made")?; pipes.push(a); empty.push(b); }
        let timing = have.contains(Features::TIMESTAMP_QUERY).then(|| Timing {
            set: dev.create_query_set(&QuerySetDescriptor { label: None, ty: QueryType::Timestamp, count: 24 }), buf: dev.create_buffer(&BufferDescriptor { label: None, size: 24 * 256, usage: BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC, mapped_at_creation: false }), reads: vec![], period: queue.get_timestamp_period() as f64,
        });
        Ok(Card { dev, queue, s, buffers, files, around, format, lost, sides: Default::default(), fitted: None, volumes, volume_views, samplers, pipes, empty, nothing, set: None, size: (0, 0), timing, times: [0.0; 12], parts: [0.0; 5], hands: rayon::ThreadPoolBuilder::new().num_threads(HANDS - 1).build().map_err(|e| e.to_string())?, pages: vec![], gone: vec![], turn: vec![], frames: 0, waited: 0.0, page: 0, most })
    }

    /// Room for the numbers of one list, which is played next. None if the card is gone.
    pub fn page(&mut self, room: usize) -> Option<Page<'_>> {
        use std::sync::atomic::Ordering::Acquire;
        let _ = self.dev.poll(Maintain::Poll);
        if self.lost.load(Acquire) { return None; }
        let free = |q: &Vec<Read>| q.iter().position(|r| r.state.load(Acquire) == 2);
        let mut k = free(&self.pages);
        // as many as the card falls behind, and then it is waited for
        if k.is_none() && self.pages.len() >= 6 {
            // for the oldest alone: waiting for all would leave the card with nothing to do
            let old = (0..self.pages.len()).min_by_key(|&i| self.turn[i]).unwrap();
            let z = std::time::Instant::now();
            if let Some(q) = self.gone[old].take() { let _ = self.dev.poll(Maintain::WaitForSubmissionIndex(q)); }
            self.waited += z.elapsed().as_secs_f64() * 1e3;
            k = free(&self.pages);
        }
        self.page = k.unwrap_or_else(|| { self.pages.push(Read { buf: self.dev.create_buffer(&BufferDescriptor { label: None, size: room.min(self.most) as u64 * 4, usage: BufferUsages::MAP_WRITE | BufferUsages::COPY_SRC, mapped_at_creation: true }), state: std::sync::Arc::new(2.into()) }); self.gone.push(None); self.turn.push(0); self.pages.len() - 1 });
        Some(Page(self.pages[self.page].buf.slice(..).get_mapped_range_mut()))
    }
    /// The pictures a frame of this size is drawn by way of. What does not follow the size stays, and what was drawn into it.
    pub fn fit(&mut self, w: u32, h: u32) {
        if self.size == (w, h) { return; }
        self.size = (w, h);
        self.sides.clear();
        let old = self.set.take().map_or(vec![], |q| q.screens);
        self.set = Some(self.pictures(w, h, |i, size| if size > 0 { old.get(i).cloned() } else { None }));
    }
    /// The pictures a frame of this size is drawn by way of, but for those there are already.
    fn pictures(&self, w: u32, h: u32, kept: impl Fn(usize, i64) -> Option<Texture>) -> Set {
        let screens: Vec<Texture> = self.s.screens.iter().enumerate().map(|(i, q)| {
            if let Some(t) = kept(i, q.size) { return t; }
            let (width, height) = if q.size > 0 { (q.size as u32, q.size as u32) } else { (w.div_ceil(1 << -q.size), h.div_ceil(1 << -q.size)) };
            let unread = q.count > 1 && !(self.s.deep() && q.format == TextureFormat::Depth32Float);
            self.dev.create_texture(&TextureDescriptor {
                label: None, size: Extent3d { width, height, depth_or_array_layers: q.layers }, mip_level_count: q.mips, sample_count: q.count, dimension: TextureDimension::D2, format: q.format,
                usage: TextureUsages::RENDER_ATTACHMENT | if unread { TextureUsages::empty() } else { TextureUsages::TEXTURE_BINDING }, view_formats: &[],
            })
        }).collect();
        let views: Vec<TextureView> = screens.iter().map(|t| t.create_view(&Default::default())).collect();
        let mut groups = vec![];
        for g in list(&self.s.text["groups"]) {
            let entries = list(&g[2]);
            if entries.is_empty() { groups.push(None); continue; }
            // views made for this group alone
            let own: Vec<Option<TextureView>> = entries.iter().map(|e| match e[0].as_str() {
                Some("shadow") => Some(screens[num(&e[1]) as usize].create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..Default::default() })),
                Some("level") => Some(level(&screens[num(&e[1]) as usize], num(&e[3]) as u32, num(&e[4]) as u32)),
                _ => None,
            }).collect();
            let entries: Vec<BindGroupEntry> = entries.iter().enumerate().map(|(k, e)| {
                let (kind, i) = (e[0].as_str().unwrap_or(""), num(&e[1]) as usize);
                BindGroupEntry { binding: e.get(2).and_then(|v| v.as_u64()).unwrap_or(k as u64) as u32, resource: match kind {
                    "buffer" => self.buffers[i].as_entire_binding(), "screen" => BindingResource::TextureView(&views[i]), "around" => BindingResource::TextureView(self.around.as_ref().expect("no surroundings")), "file" => BindingResource::TextureView(&self.files.views[i]), "volume" => BindingResource::TextureView(&self.volume_views[i]),
                    "shadow" | "level" => BindingResource::TextureView(own[k].as_ref().unwrap()),
                    name => BindingResource::Sampler(&self.samplers.iter().find(|q| q.0 == name).unwrap_or_else(|| panic!("nothing called {name}")).1),
                } }
            }).collect();
            let slot = num(&g[1]) as u32;
            let layout = match &self.pipes[num(&g[0]) as usize] { Pipe::Draw(p) => p.get_bind_group_layout(slot), Pipe::Work(p) => p.get_bind_group_layout(slot) };
            groups.push(Some(self.dev.create_bind_group(&BindGroupDescriptor { label: None, layout: &layout, entries: &entries })));
        }
        Set { screens, views, groups, levels: Default::default() }
    }
    /// Films go on: what there is new of them goes to the card.
    pub fn films(&self) { for (f, t) in &self.files.films { if let Some(b) = f.take() { crate::around::write(&self.queue, t, 0, &b, f.size.0 * 4, f.size.0, f.size.1); } } }
    /// One list of commands for a picture from another camera. It has pictures of its own, as large as itself; the shadows and the picture of the frame before are those of the main camera.
    pub fn aside(&mut self, view: u32, c: &[u32]) {
        let Some(name) = self.s.text["views"][view as usize].as_str().map(str::to_string) else { return };
        let Some(to) = self.files.live.get(&name).cloned() else { return };
        let (mut set, t) = self.sides.remove(&name).unwrap_or_else(|| {
            let main = &self.set.as_ref().expect("fit() comes first").screens;
            let set = self.pictures(to.width(), to.height(), |i, size| if size > 0 || self.s.echo > 0 && !self.s.bends && i == self.s.echo { Some(main[i].clone()) } else { None });
            let t = self.dev.create_texture(&TextureDescriptor { label: None, size: to.size(), mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2, format: self.format, usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING, view_formats: &[] });
            (set, t)
        });
        let from = t.create_view(&Default::default());
        self.run(&mut set, c, &from, false);
        self.sides.insert(name, (set, t));
        // colours are for the eye in both
        let (dev, format) = (&self.dev, TextureFormat::Rgba8Unorm);
        let (pipe, smooth) = self.fitted.get_or_insert_with(|| (crate::around::filler(dev, FIT, "fs", format), dev.create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..Default::default() })));
        let mut enc = dev.create_command_encoder(&Default::default());
        crate::around::fill(dev, &mut enc, pipe, &to.create_view(&TextureViewDescriptor { format: Some(format), ..Default::default() }), &[BindingResource::TextureView(&from), BindingResource::Sampler(smooth)]);
        self.queue.submit([enc.finish()]);
    }

    /// Plays one list of commands into a picture.
    pub fn play(&mut self, c: &[u32], target: &TextureView) {
        let mut set = self.set.take().expect("fit() comes first");
        self.run(&mut set, c, target, true);
        self.set = Some(set);
    }
    fn run(&mut self, set: &mut Set, c: &[u32], target: &TextureView, main: bool) {
        let begun = std::time::Instant::now();
        // what is sent goes before all the rest whatever its place in the list; views the list asks for are made once; where each pass ends, and about how long it takes to write down
        let (mut i, mut sends, mut ends, mut all, mut cost) = (0, vec![], vec![], 0, 0);
        while i < c.len() {
            let op = c[i];
            let a = &c[i + 1..];
            let mut want = |t: u32, layer: u32, mip: u32| { set.levels.entry((t, layer, mip)).or_insert_with(|| level(&set.screens[t as usize], layer, mip)); };
            match op {
                1 => { sends.push([a[0], a[1], a[2], a[3]]); cost += 1 }
                14 => want(0, a[0], 0), 17 => want(a[0], a[1], 0), 16 => for k in 0..a[2] as usize { let q = &a[3 + k * 4..]; want(q[0], q[1], q[2]); },
                _ => {}
            }
            cost += match op { 7 => 5, 3 | 5 | 6 | 9 | 11 | 15 | 18 => 1, _ => 0 };
            i += 1 + long(op, a);
            if op == 7 { all += std::mem::take(&mut cost); ends.push((i, all)); }
        }
        if let Some(q) = ends.last_mut() { q.0 = c.len(); } else { ends.push((c.len(), 1)); all = 1; }
        let pen = Pen { dev: &self.dev, queue: &self.queue, s: &self.s, buffers: &self.buffers, pipes: &self.pipes, empty: &self.empty, nothing: &self.nothing, volumes: &self.volumes, set: &*set, target, times: self.timing.as_ref().filter(|_| main).map(|t| &t.set) };
        // passes know nothing of each other: runs of them about as long as each other are written down at the same time
        let hands = if tells() { 1 } else { (all / WORTH).clamp(1, HANDS) };
        let mut runs = vec![];
        let (mut from, mut done) = (0, 0);
        for (k, &(end, sum)) in ends.iter().enumerate() {
            let left = hands - runs.len();
            // it ends here if that is nearer to a fair share than after the next pass
            let fair = done + (all - done) / left;
            if k + 1 == ends.len() || left > 1 && (sum >= fair || ends[k + 1].1 - fair.min(ends[k + 1].1) > fair - sum) { runs.push(&c[from..end]); (from, done) = (end, sum); }
        }
        let mut wrote = 0.0;
        let page = &self.pages[self.page];
        let mut first = self.dev.create_command_encoder(&Default::default());
        let mut send = || { let z = std::time::Instant::now(); for q in &sends { if q[3] > 0 { first.copy_buffer_to_buffer(&page.buf, q[2] as u64 * 4, &self.buffers[q[0] as usize], q[1] as u64, q[3] as u64 * 4); } } page.buf.unmap(); wrote = z.elapsed().as_secs_f64(); };
        let mut lists: Vec<Option<(CommandEncoder, u32)>> = runs.iter().map(|_| None).collect();
        if let ([one], [run]) = (&mut lists[..], &runs[..]) { send(); *one = Some(pen.record(run)); } else {
            self.hands.in_place_scope(|scope| {
                let mut each = lists.iter_mut().zip(&runs);
                let mine = each.next();
                for (to, run) in each { let pen = &pen; scope.spawn(move |_| *to = Some(pen.record(run))); }
                send();
                if let Some((to, run)) = mine { *to = Some(pen.record(run)); }
            });
        }
        let recorded = begun.elapsed().as_secs_f64();
        let taken = lists.iter().flatten().fold(0, |t, q| t | q.1);
        let mut lists: Vec<CommandEncoder> = lists.into_iter().flatten().map(|q| q.0).collect();
        let enc = lists.last_mut().unwrap();
        let mut reading = None;
        if let (Some(t), true) = (&mut self.timing, main) {
            use std::sync::atomic::Ordering::*;
            // the times of a frame a few back, if they have come
            for r in &t.reads {
                if r.state.load(Acquire) == 2 {
                    { let m = r.buf.slice(..).get_mapped_range(); let q: Vec<u64> = m.chunks_exact(256).map(|b| u64::from_le_bytes(b[..8].try_into().unwrap())).collect(); for k in 0..12 { let ms = q[k * 2 + 1].wrapping_sub(q[k * 2]) as f64 * t.period / 1e6; self.times[k] = if ms < 1e4 { ms } else { 0.0 }; } self.times[7] = q[5].wrapping_sub(q[0]) as f64 * t.period / 1e6; }
                    r.buf.unmap();
                    r.state.store(0, Release);
                }
            }
            let k = t.reads.iter().position(|r| r.state.load(Acquire) == 0).or_else(|| (t.reads.len() < 5).then(|| { t.reads.push(Read { buf: self.dev.create_buffer(&BufferDescriptor { label: None, size: 24 * 256, usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST, mapped_at_creation: false }), state: Default::default() }); t.reads.len() - 1 }));
            if let Some(k) = k {
                // a time nobody took would be waited for without end
                for q in 0..24 { if taken >> q & 1 == 1 { enc.resolve_query_set(&t.set, q..q + 1, &t.buf, q as u64 * 256); } }
                enc.copy_buffer_to_buffer(&t.buf, 0, &t.reads[k].buf, 0, 24 * 256);
                t.reads[k].state.store(1, Release);
                reading = Some(k);
            }
        }
        let z = std::time::Instant::now();
        let whole: Vec<CommandBuffer> = [first].into_iter().chain(lists).map(|q| q.finish()).collect();
        let closed = z.elapsed().as_secs_f64();
        let index = self.queue.submit(whole);
        let handed = z.elapsed().as_secs_f64();
        self.frames += 1;
        (self.gone[self.page], self.turn[self.page]) = (Some(index), self.frames);
        let state = page.state.clone();
        state.store(1, std::sync::atomic::Ordering::Release);
        page.buf.slice(..).map_async(MapMode::Write, move |r| state.store(if r.is_ok() { 2 } else { 0 }, std::sync::atomic::Ordering::Release));
        if let (Some(k), Some(t)) = (reading, &self.timing) {
            let state = t.reads[k].state.clone();
            t.reads[k].buf.slice(..).map_async(MapMode::Read, move |r| state.store(if r.is_ok() { 2 } else { 0 }, std::sync::atomic::Ordering::Release));
        }
        let _ = self.dev.poll(Maintain::Poll);
        for (k, v) in [wrote, recorded - wrote, closed, handed - closed, z.elapsed().as_secs_f64() - handed].into_iter().enumerate() { self.parts[k] += v * 1e3; }
    }
}

/// So many passes at once at most, and how much there must be for each more: waking another thread takes as long as writing down a few draws.
const NONE: u32 = u32::MAX;
const HANDS: usize = 4;
const WORTH: usize = 200;
/// What writing down commands needs; many threads may have it at once.
struct Pen<'a> { dev: &'a Device, queue: &'a Queue, s: &'a Shape, buffers: &'a [Buffer], pipes: &'a [Pipe], empty: &'a [Vec<u32>], nothing: &'a Buffer, volumes: &'a [Texture], set: &'a Set, target: &'a TextureView, times: Option<&'a QuerySet> }
impl Pen<'_> {
    /// Some of a frame's passes; also which times they take.
    fn record(&self, c: &[u32]) -> (CommandEncoder, u32) {
        let (set, s, target) = (self.set, self.s, self.target);
        let mut enc = self.dev.create_command_encoder(&Default::default());
        let clear = |view, resolve, store: bool| Some(RenderPassColorAttachment { view, resolve_target: resolve, ops: Operations { load: LoadOp::Clear(Color::BLACK), store: if store { StoreOp::Store } else { StoreOp::Discard } } });
        let mut draw: Option<RenderPass<'static>> = None;
        let mut work: Option<ComputePass<'static>> = None;
        let mut last = 0;
        let time = self.times;
        let taken = std::cell::Cell::new(0u32);
        let stamps = |a: Option<u32>, b: Option<u32>| { for q in [a, b].into_iter().flatten() { taken.set(taken.get() | 1 << q); } time.filter(|_| a.is_some() || b.is_some()).map(|query_set| RenderPassTimestampWrites { query_set, beginning_of_pass_write_index: a, end_of_pass_write_index: b }) };
        let mut i = 0;
        while i < c.len() {
            let op = c[i];
            let a = &c[i + 1..];
            i += 1 + long(op, a);
            macro_rules! pass { ($colors:expr, $depth:expr, $times:expr) => { { draw = Some(enc.begin_render_pass(&RenderPassDescriptor { label: None, color_attachments: $colors, depth_stencil_attachment: $depth, timestamp_writes: $times, occlusion_query_set: None }).forget_lifetime()); } } }
            let depth = |view, load, store: bool| Some(RenderPassDepthStencilAttachment { view, depth_ops: Some(Operations { load, store: if store { StoreOp::Store } else { StoreOp::Discard } }), stencil_ops: None });
            match op {
                19 | 1 => {}
                2 => {
                    let p = a[0];
                    let times = stamps(if p < 9 { Some(if p == 8 { 14 } else { p * 2 }) } else { None }, if p != 8 { Some(if p > 8 { 15 } else { p * 2 + 1 }) } else { None });
                    let v = &set.views;
                    match p {
                        1 => {
                            let mut colors = vec![clear(&v[1], Some(&v[3]), s.bends)];
                            if s.corners { colors.push(clear(&v[4], Some(&v[5]), s.bends)); }
                            pass!(&colors, depth(&v[2], LoadOp::Clear(1.0), s.deep()), times)
                        }
                        8 => pass!(&[clear(&v[s.air], None, true), clear(&v[s.air + 1], None, true)], None, times),
                        4 => pass!(&[clear(&v[s.wall], None, false)], None, times),
                        3 => pass!(&[clear(&v[6], None, true)], None, times),
                        p if p > 8 => pass!(&[clear(&v[s.air + p as usize - 7], None, true)], None, times),
                        _ => pass!(&[clear(target, None, true)], None, times),
                    }
                }
                20 => {
                    let v = &set.views;
                    let on = |view, resolve_target| Some(RenderPassColorAttachment { view, resolve_target, ops: Operations { load: LoadOp::Load, store: StoreOp::Store } });
                    let mut colors = vec![on(&v[1], Some(&v[3]))];
                    if s.corners { colors.push(on(&v[4], Some(&v[5]))); }
                    pass!(&colors, depth(&v[2], LoadOp::Load, true), None)
                }
                3 if work.is_some() => { last = a[0]; if let Pipe::Work(p) = &self.pipes[a[0] as usize] { work.as_mut().unwrap().set_pipeline(p) } }
                4 if work.is_some() => work.as_mut().unwrap().set_bind_group(a[0], set.groups[a[1] as usize].as_ref(), &[]),
                // all there is in a pass, up to its end
                3 | 4 | 5 | 6 | 8 | 9 | 15 | 18 => {
                    let from = i - 1 - long(op, a);
                    while c[i] != 7 { if c[i] == 3 { last = c[i + 1]; } i += 1 + long(c[i], &c[i + 1..]); }
                    self.draws(draw.as_mut().unwrap(), &c[from..i]);
                }
                10 => {
                    let p = a[0];
                    if self.times.is_some() && p != 7 { taken.set(taken.get() | 1 << (p * 2) | if p < 7 { 2 << (p * 2) } else { 0 }); }
                    let times = time.filter(|_| p != 7).map(|query_set| ComputePassTimestampWrites { query_set, beginning_of_pass_write_index: Some(p * 2), end_of_pass_write_index: (p < 7).then_some(p * 2 + 1) });
                    work = Some(enc.begin_compute_pass(&ComputePassDescriptor { label: None, timestamp_writes: times }).forget_lifetime());
                }
                11 => work.as_mut().unwrap().dispatch_workgroups(a[0], a[1], a[2]),
                12 => enc.clear_buffer(&self.buffers[a[0] as usize], a[1] as u64, Some(a[2] as u64)),
                13 => { let t = &self.volumes[a[0] as usize]; let to = &self.volumes[a[1] as usize]; enc.copy_texture_to_texture(t.as_image_copy(), TexelCopyTextureInfo { origin: Origin3d { x: 0, y: a[2], z: 0 }, ..to.as_image_copy() }, t.size()) }
                14 => pass!(&[], depth(&set.levels[&(0, a[0], 0)], LoadOp::Clear(1.0), true), stamps((a[1] & 1 != 0).then_some(0), (a[1] & 2 != 0).then_some(1))),
                17 => pass!(&[], depth(&set.levels[&(a[0], a[1], 0)], LoadOp::Clear(1.0), true), None),
                16 => {
                    let colors: Vec<_> = (0..a[2] as usize).map(|k| { let q = &a[3 + k * 4..]; Some(RenderPassColorAttachment { view: &set.levels[&(q[0], q[1], q[2])], resolve_target: None, ops: Operations { load: if q[3] == 2 { LoadOp::Load } else { LoadOp::Clear(if q[3] > 0 { Color::WHITE } else { Color::TRANSPARENT }) }, store: StoreOp::Store } }) }).collect();
                    pass!(&colors, None, stamps(a[0].checked_sub(1), a[1].checked_sub(1)))
                }
                7 => {
                    draw = None; work = None;
                    if tells() {
                        eprint!("pass before word {i}, last program {last}: ");
                        self.queue.submit([std::mem::replace(&mut enc, self.dev.create_command_encoder(&Default::default())).finish()]);
                        let z = std::time::Instant::now();
                        let _ = self.dev.poll(Maintain::Wait);
                        eprintln!("{:.1} ms", z.elapsed().as_secs_f64() * 1e3);
                    }
                }
                o => panic!("bad command {o} at {i}"),
            }
        }
        drop((draw, work));
        (enc, taken.get())
    }
    /// What one pass draws. wgpu looks at everything that is set, whether or not it was so before: what was is left out.
    fn draws(&self, d: &mut RenderPass<'static>, c: &[u32]) {
        let (mut i, mut ordered, mut bound) = (0, NONE, 0u32);
        let (mut groups, mut streams) = ([NONE; 4], [[NONE; 2]; 8]);
        while i < c.len() {
            let op = c[i];
            let a = &c[i + 1..];
            i += 1 + long(op, a);
            match op {
                3 => if let Pipe::Draw(p) = &self.pipes[a[0] as usize] { d.set_pipeline(p); for k in &self.empty[a[0] as usize] { if bound >> k & 1 == 0 { bound |= 1 << k; d.set_vertex_buffer(*k, self.nothing.slice(..)); } } },
                4 => if std::mem::replace(&mut groups[a[0] as usize], a[1]) != a[1] { d.set_bind_group(a[0], self.set.groups[a[1] as usize].as_ref(), &[]) },
                5 => if std::mem::replace(&mut streams[a[0] as usize], [a[1], a[2]]) != [a[1], a[2]] { bound |= 1 << a[0]; d.set_vertex_buffer(a[0], self.buffers[a[1] as usize].slice(a[2] as u64..)) },
                6 => if ordered != NONE { d.draw_indexed(0..a[0], 0, a[2]..a[2] + a[1]) } else { d.draw(0..a[0], a[2]..a[2] + a[1]) },
                8 => if std::mem::replace(&mut ordered, a[0]) != a[0] { d.set_index_buffer(self.buffers[a[0] as usize].slice(..), IndexFormat::Uint32) },
                9 => d.draw(0..a[0], 0..1),
                18 => d.draw(0..a[0], a[2]..a[2] + a[1]),
                15 => d.draw_indirect(&self.buffers[a[0] as usize], a[1] as u64),
                o => panic!("command {o} in the middle of a pass"),
            }
        }
    }
}

/// A picture of any size drawn into another.
const FIT: &str = "@group(0) @binding(0) var a: texture_2d<f32>; @group(0) @binding(1) var s: sampler;
struct Out { @builtin(position) clip: vec4f, @location(0) uv: vec2f }
@vertex fn vs(@builtin(vertex_index) i: u32) -> Out { let q = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.0; return Out(vec4f(q.x * 2.0 - 1.0, 1.0 - q.y * 2.0, 0.0, 1.0), q); }
@fragment fn fs(i: Out) -> @location(0) vec4f { let p = vec2f(dpdx(i.uv.x), dpdy(i.uv.y)) * 0.25; return (textureSampleLevel(a, s, i.uv - p, 0.0) + textureSampleLevel(a, s, i.uv + p, 0.0) + textureSampleLevel(a, s, i.uv + vec2f(p.x, -p.y), 0.0) + textureSampleLevel(a, s, i.uv + vec2f(-p.x, p.y), 0.0)) * 0.25; }";
/// How many words follow a command.
fn long(op: u32, a: &[u32]) -> usize {
    match op { 7 | 20 => 0, 2 | 3 | 8 | 9 | 10 | 19 => 1, 4 | 14 | 15 | 17 => 2, 5 | 6 | 11 | 12 | 13 | 18 => 3, 1 => 4, 16 => 3 + a[2] as usize * 4, o => panic!("bad command {o}") }
}
fn level(t: &Texture, layer: u32, mip: u32) -> TextureView {
    t.create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2), base_array_layer: layer, array_layer_count: Some(1), base_mip_level: mip, mip_level_count: Some(1), ..Default::default() })
}

/// BOB_TELL=1 in the surroundings: every program and every pass by itself, waited for and told of, to find the one that is stuck.
fn tells() -> bool { static T: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *T.get_or_init(|| std::env::var("BOB_TELL").is_ok()) }
/// What a program is given, from what it declares and what the scene's groups list. The browser works that out from what is read, but wgpu counts less as read than it.
fn layouts(dev: &Device, s: &Shape, pipe: usize, m: &naga::Module, compute: bool) -> Vec<BindGroupLayout> {
    let mut slots: Vec<Vec<u32>> = vec![];
    for g in list(&s.text["groups"]) {
        if num(&g[0]) as usize != pipe || list(&g[2]).is_empty() { continue; }
        let slot = num(&g[1]) as usize;
        if slots.len() <= slot { slots.resize(slot + 1, vec![]); }
        if slots[slot].is_empty() { slots[slot] = list(&g[2]).iter().enumerate().map(|(k, e)| e.get(2).and_then(|v| v.as_u64()).unwrap_or(k as u64) as u32).collect(); }
    }
    slots.iter().enumerate().map(|(slot, wanted)| {
        let entries: Vec<BindGroupLayoutEntry> = m.global_variables.iter().filter_map(|(_, v)| {
            use naga::{AddressSpace, ImageClass, ImageDimension, StorageAccess as A, TypeInner};
            let b = v.binding.as_ref().filter(|b| b.group == slot as u32 && wanted.contains(&b.binding))?;
            let writes = |a: A| a.contains(A::STORE) || a.contains(A::ATOMIC);
            let mut both = ShaderStages::VERTEX_FRAGMENT;
            let ty = match (&m.types[v.ty].inner, v.space) {
                (_, AddressSpace::Uniform) => BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                (_, AddressSpace::Storage { access }) => { if writes(access) { both = ShaderStages::FRAGMENT; } BindingType::Buffer { ty: BufferBindingType::Storage { read_only: !writes(access) }, has_dynamic_offset: false, min_binding_size: None } }
                (TypeInner::Sampler { comparison }, _) => BindingType::Sampler(if *comparison { SamplerBindingType::Comparison } else { SamplerBindingType::Filtering }),
                (TypeInner::Image { dim, arrayed, class }, _) => {
                    let view_dimension = match (dim, arrayed) { (ImageDimension::D2, true) => TextureViewDimension::D2Array, (ImageDimension::D3, _) => TextureViewDimension::D3, (ImageDimension::Cube, false) => TextureViewDimension::Cube, (ImageDimension::Cube, true) => TextureViewDimension::CubeArray, (ImageDimension::D1, _) => TextureViewDimension::D1, _ => TextureViewDimension::D2 };
                    match class {
                        ImageClass::Depth { multi } => BindingType::Texture { sample_type: TextureSampleType::Depth, view_dimension, multisampled: *multi },
                        ImageClass::Sampled { kind, multi } => BindingType::Texture { sample_type: match kind { naga::ScalarKind::Uint => TextureSampleType::Uint, naga::ScalarKind::Sint => TextureSampleType::Sint, _ => TextureSampleType::Float { filterable: !*multi } }, view_dimension, multisampled: *multi },
                        ImageClass::Storage { format, access } => { both = ShaderStages::FRAGMENT; BindingType::StorageTexture { access: match (access.contains(A::LOAD), access.contains(A::STORE)) { (true, true) => StorageTextureAccess::ReadWrite, (true, false) => StorageTextureAccess::ReadOnly, _ => StorageTextureAccess::WriteOnly }, format: format_of(&format!("{format:?}").to_lowercase()), view_dimension } }
                    }
                }
                other => panic!("cannot bind {other:?}"),
            };
            Some(BindGroupLayoutEntry { binding: b.binding, visibility: if compute { ShaderStages::COMPUTE } else { both }, ty, count: None })
        }).collect();
        dev.create_bind_group_layout(&BindGroupLayoutDescriptor { label: None, entries: &entries })
    }).collect()
}
/// Says which programs take long to make.
struct Slow<'a>(std::time::Instant, usize, &'a str);
impl Drop for Slow<'_> { fn drop(&mut self) { let t = self.0.elapsed().as_millis(); if t > 1000 || tells() { eprintln!("program {} ({}) took {t} ms to make", self.1, self.2); } } }

/// One program of the scene, and which slots for corners it leaves empty.
fn pipe(dev: &Device, s: &Shape, i: usize, code: &str, format: TextureFormat) -> (Pipe, Vec<u32>) {
    let role = s.roles[i].as_str();
    // BOB_SWAP='this=>that': tries a change to every program without building anything
    let swapped = std::env::var("BOB_SWAP").ok().map(|q| q.split("&&").filter_map(|q| q.split_once("=>")).fold(code.to_string(), |c, (a, b)| c.replace(a, b)));
    let code = swapped.as_deref().unwrap_or(code);
    // reads past an end are caught as in the browser, which programs count on; that every loop ends is known, and guarding them is what costs
    let checks = ShaderRuntimeChecks { force_loop_bounding: std::env::var("BOB_LOOPS").is_ok(), ..ShaderRuntimeChecks::checked() };
    let parsed = match naga::front::wgsl::parse_str(code) { Ok(m) => m, Err(e) => panic!("program {i} ({role}): {}", e.emit_to_string(code)) };
    let layouts = layouts(dev, s, i, &parsed, role == "compute");
    let layout = dev.create_pipeline_layout(&PipelineLayoutDescriptor { label: None, bind_group_layouts: &layouts.iter().collect::<Vec<_>>(), push_constant_ranges: &[] });
    let begun = std::time::Instant::now();
    if tells() { eprintln!("program {i} ({role}) begun"); }
    let module = unsafe { dev.create_shader_module_trusted(ShaderModuleDescriptor { label: Some(role), source: ShaderSource::Naga(std::borrow::Cow::Owned(parsed)) }, checks) };
    let _slow = Slow(begun, i, role);
    if role == "compute" {
        return (Pipe::Work(dev.create_compute_pipeline(&ComputePipelineDescriptor { label: Some(role), layout: Some(&layout), module: &module, entry_point: None, compilation_options: Default::default(), cache: None })), vec![]);
    }
    let first = |r: &str| s.roles.iter().position(|q| q == r).unwrap_or(0);
    let plain = |format| Some(ColorTargetState { format, blend: None, write_mask: ColorWrites::ALL });
    let blend = |format, color, alpha| Some(ColorTargetState { format, blend: Some(BlendState { color, alpha }), write_mask: ColorWrites::ALL });
    let hidden = |format| Some(ColorTargetState { format, blend: None, write_mask: ColorWrites::empty() });
    let half = TextureFormat::Rgba16Float;
    let light = |f: &dyn Fn(TextureFormat) -> Option<ColorTargetState>| if s.corners { vec![f(s.glow), f(s.glow)] } else { vec![f(s.glow)] };
    let glassy = |f| blend(f, OVER, OVER);
    let both = |k: usize| if s.sheer[k] & 1 != 0 { None } else { Some(Face::Back) };
    const BASE: [Stream; 2] = [CORNERS, COPIES];
    // corners, targets, or none if there is nothing to colour, which side to leave out, strip, depth: written and how compared, four samples
    let (mut streams, mut targets, mut cull, mut strip, mut depth, mut four): (Vec<Stream>, Option<Vec<Option<ColorTargetState>>>, Option<Face>, bool, Option<(bool, CompareFunction)>, bool) = (vec![], None, None, false, None, false);
    match role {
        "shade" => { streams = BASE.to_vec(); cull = Some(Face::Back); depth = Some((true, CompareFunction::Less)) }
        "bodies" => { streams = vec![CORNERS, COPIES, None, TIES, MOVES]; cull = Some(Face::Back); depth = Some((true, CompareFunction::Less)) }
        "film" => targets = Some(vec![plain(format)]),
        "print" => targets = Some(vec![blend(format, OVER, OVER)]),
        "sky" => { targets = Some(light(&plain)); depth = Some((false, CompareFunction::LessEqual)); four = true }
        "lit" => {
            let k = i - 3;
            streams = s.streams(&match s.levelled[k] { 2 => vec![CORNERS, COPIES, FADES, TIES, MOVES], 0 => BASE.to_vec(), _ => vec![CORNERS, COPIES, FADES] }, k);
            targets = Some(if s.sheer[k] & 2 != 0 { light(&glassy) } else { light(&plain) });
            cull = both(k);
            depth = Some((s.sheer[k] & 130 != 2, CompareFunction::Less));
            four = true
        }
        "holes" => {
            let k = s.holes[i - first("holes")] as usize;
            streams = s.streams(&if s.levelled[k] == 2 { vec![CORNERS, COPIES, None, TIES, MOVES] } else { BASE.to_vec() }, k);
            if s.sheer[k] & 4 != 0 { targets = Some(vec![]) }
            cull = both(k);
            depth = Some((true, CompareFunction::Less))
        }
        "cells" => { streams = s.streams(&BASE, i - first("cells")); targets = Some(vec![hidden(TextureFormat::R8Unorm)]) }
        "marks" => {
            let k = i - first("marks");
            streams = s.streams(&if s.levelled[k] == 2 { vec![CORNERS, COPIES, None, TIES, MOVES] } else { BASE.to_vec() }, k);
            targets = Some(vec![blend(TextureFormat::Rgba8Unorm, MOST, MOST)]);
            cull = both(k)
        }
        "corner" => targets = Some(vec![plain(TextureFormat::Rg16Float)]),
        "air" => targets = Some(vec![plain(half), plain(half)]),
        "blend" => targets = Some(vec![plain(half)]),
        "glow" => targets = Some(vec![plain(s.glow)]),
        "rise" => targets = Some(vec![blend(s.glow, ONE, ONE)]),
        "lamps" => { targets = Some(vec![blend(half, ONE, ONE), blend(half, ONE, ONE)]); strip = true }
        "puff" => { targets = Some(vec![blend(half, ONE, ONE), blend(TextureFormat::R8Unorm, FADE, FADE), blend(s.glow, ONE, ONE)]); strip = true }
        "grains" => { targets = Some(light(&glassy)); depth = Some((false, CompareFunction::Less)); four = true }
        "laid" => targets = Some(vec![blend(half, OVER, ZERO_ONE)]),
        "laid_add" => { targets = Some(vec![blend(half, ONE, ZERO_ONE)]); strip = true }
        "add" => {
            let mut t = vec![blend(s.glow, ONE, ONE)];
            if s.corners { t.push(hidden(s.glow)); }
            targets = Some(t); strip = true; depth = Some((false, CompareFunction::Less)); four = true
        }
        o => panic!("no part called {o}"),
    }
    // wgpu leaves a slot with nothing in it out and moves up what comes after: so there is something in it that no program reads
    const NONE: [&[VertexAttribute]; 5] = [&[], &[], &[at(16, 0, Float32)], &[at(17, 0, Float32)], &[at(18, 0, Float32)]];
    const LATE: [&[VertexAttribute]; 3] = [&[at(19, 0, Float32)], &[at(20, 0, Float32)], &[at(21, 0, Float32)]];
    let layouts: Vec<VertexBufferLayout> = streams.iter().enumerate().map(|(k, q)| q.map_or(VertexBufferLayout { array_stride: 0, step_mode: VertexStepMode::Vertex, attributes: if k < 5 { NONE[k] } else { LATE[k - 5] } }, |(array_stride, step_mode, attributes)| VertexBufferLayout { array_stride, step_mode, attributes })).collect();
    let p = dev.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some(role), layout: Some(&layout), vertex: VertexState { module: &module, entry_point: None, compilation_options: Default::default(), buffers: &layouts },
        primitive: PrimitiveState { topology: if strip { PrimitiveTopology::TriangleStrip } else { PrimitiveTopology::TriangleList }, front_face: if cull.is_some() || role == "lit" || role == "holes" || role == "marks" { FrontFace::Cw } else { FrontFace::Ccw }, cull_mode: cull, ..Default::default() },
        depth_stencil: depth.map(|(depth_write_enabled, depth_compare)| DepthStencilState { format: TextureFormat::Depth32Float, depth_write_enabled, depth_compare, stencil: Default::default(), bias: Default::default() }),
        multisample: MultisampleState { count: if four { 4 } else { 1 }, ..Default::default() },
        fragment: targets.as_ref().map(|targets| FragmentState { module: &module, entry_point: None, compilation_options: Default::default(), targets }), multiview: None, cache: None,
    });
    (Pipe::Draw(p), streams.iter().enumerate().filter(|(_, q)| q.is_none()).map(|(k, _)| k as u32).collect())
}
