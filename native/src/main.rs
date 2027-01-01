//! bob for Windows. It loads a game written in Blood, the same source the page runs as wasm, here built as a library, and plays its commands on Vulkan, or on DirectX 12 with --dx12, whose compiler takes far longer over large programs.
//!   bob starter/game.json [--build]          plays what the file describes, see game.rs; --build has Blood build it first
//!   bob pack starter/game.json build/MyGame  builds it and makes a folder that can be given away: an .exe, the game, and the files it needs
//!   bob game.dll game [--begin game_new] [--file a.glb] [--text a.glb] [--number 3] ...   the same by hand: what the game is begun with, in order
//!       [--font system-ui]        letters for its text, as one more file, see font.rs
//!       [--sky sky/dusk]          six pictures of a sky box, as one more file, see around.rs
//!       [--sound shot.ogg] ...    its recordings in order, - for one it makes itself; --quiet begins without sound, M turns it on and off
//!   and with any of them: [--base demo/] [--lock] [--full] [--dx12] [--free] [--size 1280x720] [--bench 600] [--shot out.png] [--time 30]
//! --lock: a click catches the mouse, for looking about; Escape lets go of it. --full: all of the screen, as F11 does. --free: no waiting for the screen. --bench: that many frames without a window, and what they cost. --shot: one picture, without a window.
//! Without any words it plays the game.json that lies beside it.
mod around;
mod card;
mod disk;
mod files;
mod film;
mod font;
mod game;
mod pad;
mod program;
mod sound;
use card::Card;
use game::{Plan, Wish};
use program::Program;
use std::{sync::Arc, time::Instant};
use wgpu::*;
use winit::{application::ApplicationHandler, event::*, event_loop::{ActiveEventLoop, EventLoop}, keyboard::{Key, KeyCode, NamedKey, PhysicalKey}, window::{CursorGrabMode, Fullscreen, Window, WindowId}};

fn instance(vulkan: bool) -> Instance {
    let near = |n: &str| std::env::current_exe().ok().and_then(|p| Some(p.parent()?.join(n))).filter(|p| p.exists()).map(|p| p.to_string_lossy().into_owned());
    // Microsoft's newer compiler makes quicker programs, if it lies beside this one
    let shader_compiler = match (near("dxcompiler.dll"), near("dxil.dll")) { (Some(dxc_path), Some(dxil_path)) => Dx12Compiler::DynamicDxc { dxc_path, dxil_path }, _ => Dx12Compiler::Fxc };
    let of = |backends| Instance::new(&InstanceDescriptor { backends, flags: InstanceFlags::empty(), backend_options: BackendOptions { dx12: Dx12BackendOptions { shader_compiler: shader_compiler.clone() }, ..Default::default() } });
    if vulkan { let i = of(Backends::VULKAN); if i.enumerate_adapters(Backends::VULKAN).iter().any(|a| a.get_info().device_type != DeviceType::Cpu) { return i; } eprintln!("there is no Vulkan here: DirectX 12 in its place"); }
    of(Backends::DX12)
}
fn adapter(i: &Instance, s: Option<&Surface>) -> Result<Adapter, String> {
    pollster::block_on(i.request_adapter(&RequestAdapterOptions { power_preference: PowerPreference::HighPerformance, compatible_surface: s, force_fallback_adapter: false })).ok_or_else(|| "no graphics card that can do this".into())
}

/// One frame, but for its last list, which is for the screen: how many words that has, or nothing if the scene is another one now and everything is to be made anew.
fn frame(p: &mut Program, c: &mut Card, t: f32, wide: f32) -> Result<Option<usize>, String> {
    c.films();
    loop {
        let n = { let mut to = c.page(p.room).ok_or("the graphics card is gone")?; p.list(t, wide, to.numbers())? };
        match p.cmd[0] {
            // pictures from other cameras come first, each a whole list of its own
            19 => c.aside(p.cmd[1], &p.cmd[..n]),
            21 => return if p.again() { Ok(None) } else { Err("the game wants everything anew but has no `again`".into()) },
            _ => return Ok(Some(n)),
        }
    }
}
/// BOB_CALL='demo_turn_to 19 300' calls that once, a while after the beginning; BOB_CALL=lose takes the graphics card away.
fn called(p: &Program, c: &Card) {
    let Some(q) = std::env::var("BOB_CALL").ok().filter(|q| !q.is_empty()) else { return };
    let (name, rest) = q.split_once(' ').unwrap_or((&q, ""));
    if name == "lose" { c.dev.destroy(); let _ = c.dev.poll(Maintain::Wait); } else { p.call(name, &rest.split(' ').filter_map(|n| n.parse().ok()).collect::<Vec<_>>()); }
}

/// Frames without a window, for measuring and for looking at one.
fn unseen(p: &mut Program, w: &Wish) -> Result<(), String> {
    let a = adapter(&instance(w.vulkan), None)?;
    let begun = Instant::now();
    let format = TextureFormat::Bgra8Unorm;
    let mut c = Card::new(&a, p, &w.base, format)?;
    let ready = begun.elapsed();
    let (wide, high) = w.size;
    c.fit(wide, high);
    p.resized(wide, high);
    let picture = |c: &Card| c.dev.create_texture(&TextureDescriptor { label: None, size: Extent3d { width: wide, height: high, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2, format, usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC, view_formats: &[] });
    let mut t = picture(&c);
    let mut view = t.create_view(&Default::default());
    let (warm, n) = (60, w.bench.max(60));
    let (mut game, mut blood, mut play, mut gpu, mut from) = (vec![], vec![], vec![], vec![], Instant::now());
    for i in 0..warm + n {
        if i == warm { let _ = c.dev.poll(Maintain::Wait); from = Instant::now(); c.parts = [0.0; 5]; }
        let time = w.time + (i as f32 - (warm + n) as f32) / 60.0;
        c.waited = 0.0;
        let z = Instant::now();
        p.step(time);
        let moved = z.elapsed().as_secs_f64() * 1e3;
        if i == warm / 2 { called(p, &c); }
        let Some(long) = frame(p, &mut c, time, wide as f32 / high as f32)? else { c = Card::new(&a, p, &w.base, format)?; c.fit(wide, high); p.resized(wide, high); t = picture(&c); view = t.create_view(&Default::default()); continue };
        let y = Instant::now();
        c.play(&p.cmd[..long], &view);
        if i >= warm { game.push(moved); blood.push((y - z).as_secs_f64() * 1e3 - c.waited); play.push(y.elapsed().as_secs_f64() * 1e3); gpu.push(c.times[7]); }
    }
    let _ = c.dev.poll(Maintain::Wait);
    let wall = from.elapsed().as_secs_f64() * 1e3 / n as f64;
    let mid = |v: &mut Vec<f64>| { v.sort_by(f64::total_cmp); v[v.len() / 2] };
    gpu.retain(|v| *v > 0.0);
    if blood.is_empty() { return Ok(()); }
    if gpu.is_empty() { gpu.push(0.0); }
    println!("{} on {:?}: ready in {:.0} ms; a frame {:.3} ms, blood {:.3} (the game {:.3}), play {:.3}, card {:.3}", a.get_info().name, a.get_info().backend, ready.as_secs_f64() * 1e3, wall, mid(&mut blood), mid(&mut game), mid(&mut play), mid(&mut gpu));
    let q = c.parts.map(|v| v / n as f64);
    println!("of play: writing {:.3}, recording {:.3}, closing {:.3}, handing over {:.3}, clearing up {:.3}", q[0], q[1], q[2], q[3], q[4]);
    if let Some(path) = &w.shot {
        let row = (wide * 4).next_multiple_of(256);
        let b = c.dev.create_buffer(&BufferDescriptor { label: None, size: (row * high) as u64, usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut e = c.dev.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(t.as_image_copy(), TexelCopyBufferInfo { buffer: &b, layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, t.size());
        c.queue.submit([e.finish()]);
        b.slice(..).map_async(MapMode::Read, |_| {});
        let _ = c.dev.poll(Maintain::Wait);
        let m = b.slice(..).get_mapped_range();
        let dots: Vec<u8> = m.chunks_exact(row as usize).flat_map(|r| r[..wide as usize * 4].chunks_exact(4).flat_map(|q| [q[2], q[1], q[0], 255]).collect::<Vec<_>>()).collect();
        image::save_buffer(path, &dots, wide, high, image::ColorType::Rgba8).map_err(|e| e.to_string())?;
    }
    Ok(())
}

struct Shown { window: Arc<Window>, surface: Surface<'static>, config: SurfaceConfiguration, card: Card }
struct App { p: Program, w: Wish, shown: Option<Shown>, from: Instant, keys: Vec<KeyCode>, mouse: u32, buttons: u32, tapped: u32, owned: bool, locked: bool, ears: Option<sound::Ears>, pad: pad::Pad, near: bool, title: Option<String>, icon: Option<String>, called: bool, at: [f32; 2], look: [f32; 2], was: u32, count: u32, second: Instant, bad: Option<String> }

/// The number a page has for a key, which is what `Words.key` goes by.
fn number(k: &Key) -> u32 {
    use NamedKey::*;
    match k {
        Key::Character(c) => c.chars().next().filter(char::is_ascii_alphanumeric).map_or(0, |c| c.to_ascii_uppercase() as u32),
        Key::Named(n) => match n { Backspace => 8, Tab => 9, Enter => 13, Shift => 16, Control => 17, Alt => 18, Escape => 27, Space => 32, PageUp => 33, PageDown => 34, End => 35, Home => 36, ArrowLeft => 37, ArrowUp => 38, ArrowRight => 39, ArrowDown => 40, Insert => 45, Delete => 46, _ => 0 },
        _ => 0,
    }
}
fn button(k: KeyCode) -> u32 { use KeyCode::*; match k { Space => 4, KeyE | Enter => 8, ShiftLeft | ShiftRight => 16, Escape | KeyP => 32, _ => 0 } }

impl App {
    /// Tells the game's labels where the pointer is; whether one has it.
    fn point(&self, wheel: f32) -> bool { let Some(s) = &self.shown else { return false }; !self.locked && self.p.point(self.at, self.buttons, wheel, s.config.width as f32 / s.config.height as f32) }
    fn catch(&mut self, on: bool) {
        let Some(s) = &self.shown else { return };
        if on == self.locked { return; }
        let w = &s.window;
        self.locked = on && (w.set_cursor_grab(CursorGrabMode::Locked).is_ok() || w.set_cursor_grab(CursorGrabMode::Confined).is_ok());
        if !self.locked { let _ = w.set_cursor_grab(CursorGrabMode::None); }
        w.set_cursor_visible(!self.locked);
    }
    fn open(&mut self, on: &ActiveEventLoop) -> Result<(), String> {
        let icon = match &self.icon { Some(f) => { let i = image::load_from_memory(&disk::read(f)?).map_err(|e| format!("{f}: {e}"))?.thumbnail(64, 64).into_rgba8(); let (w, h) = i.dimensions(); winit::window::Icon::from_rgba(i.into_raw(), w, h).ok() } None => None };
        let full = self.w.full.then_some(Fullscreen::Borderless(None));
        let window = on.create_window(Window::default_attributes().with_title(self.title.as_deref().unwrap_or("Blood of Babylon")).with_window_icon(icon).with_fullscreen(full).with_inner_size(winit::dpi::PhysicalSize::new(self.w.size.0, self.w.size.1))).map_err(|e| e.to_string())?;
        self.fill(Arc::new(window))
    }
    /// Everything on the graphics card made anew, and the window's surface with it: the card was taken away, or the scene is another one. The program still knows everything, so the game goes on.
    fn again(&mut self) -> Result<(), String> {
        let Some(s) = self.shown.take() else { return Ok(()) };
        let window = s.window.clone();
        drop(s);
        let mut bad = String::new();
        for k in 0..10 { match self.fill(window.clone()) { Ok(()) => return Ok(()), Err(e) => bad = e } std::thread::sleep(std::time::Duration::from_millis(300 * (k + 1))); }
        Err(bad)
    }
    /// One frame. If the card goes in the middle of it, what was asked of it may fail anywhere.
    fn draw(&mut self) -> Result<(), String> {
        let gone = self.shown.as_ref().map(|s| s.card.lost.clone());
        let lost = || gone.as_ref().is_some_and(|g| g.load(std::sync::atomic::Ordering::Relaxed));
        let done = if lost() { Ok(Ok(())) } else { std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.one())) };
        // word that the card is gone comes only when it is asked for
        if let (Err(_), Some(q)) = (&done, &self.shown) { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| q.card.dev.poll(Maintain::Wait))); }
        if lost() { return if self.p.again() { self.again() } else { Err("the graphics card is gone and the game has no `again`".into()) }; }
        done.unwrap_or_else(|e| std::panic::resume_unwind(e))
    }
    fn fill(&mut self, window: Arc<Window>) -> Result<(), String> {
        let i = instance(self.w.vulkan);
        let surface = i.create_surface(window.clone()).map_err(|e| e.to_string())?;
        let adapter = adapter(&i, Some(&surface))?;
        let can = surface.get_capabilities(&adapter);
        let format = *can.formats.iter().find(|f| **f == TextureFormat::Bgra8Unorm).or(can.formats.iter().find(|f| !f.is_srgb())).ok_or("the window takes no plain colours")?;
        let q = window.inner_size();
        let free = [PresentMode::Immediate, PresentMode::Mailbox].into_iter().find(|m| can.present_modes.contains(m)).unwrap_or(PresentMode::Fifo);
        let config = SurfaceConfiguration { usage: TextureUsages::RENDER_ATTACHMENT, format, width: q.width.max(1), height: q.height.max(1), present_mode: if self.w.free { free } else { PresentMode::Fifo }, desired_maximum_frame_latency: 1, alpha_mode: CompositeAlphaMode::Opaque, view_formats: vec![] };
        let card = Card::new(&adapter, &self.p, &self.w.base, format)?;
        surface.configure(&card.dev, &config);
        self.shown = Some(Shown { window, surface, config, card });
        self.sized();
        Ok(())
    }
    fn sized(&mut self) {
        let Some(s) = &mut self.shown else { return };
        let q = s.window.inner_size();
        if q.width == 0 || q.height == 0 { return; }
        (s.config.width, s.config.height) = (q.width, q.height);
        s.surface.configure(&s.card.dev, &s.config);
        s.card.fit(q.width, q.height);
        self.p.resized(q.width, q.height);
    }
    fn tell(&mut self) {
        let on = |k: KeyCode| self.keys.contains(&k);
        let way = |a: [KeyCode; 2], b: [KeyCode; 2]| (a.into_iter().any(on) as i32 - b.into_iter().any(on) as i32) as f32;
        use KeyCode::*;
        let pad = if self.near { self.pad.read() } else { Default::default() };
        let go = [way([KeyD, ArrowRight], [KeyA, ArrowLeft]) + pad.go[0], way([KeyW, ArrowUp], [KeyS, ArrowDown]) + pad.go[1]];
        let long = go[0].hypot(go[1]).max(1.0);
        let held = self.keys.iter().fold(self.mouse | pad.held, |h, k| h | button(*k));
        self.look = [self.look[0] + pad.look[0], self.look[1] + pad.look[1]];
        self.p.input([go[0] / long, go[1] / long], if self.locked { [0.0; 2] } else { self.at }, self.look, held, self.tapped | held & !self.was);
        self.tapped = 0;
        self.was = held;
        self.look = [0.0; 2];
    }
    fn one(&mut self) -> Result<(), String> {
        self.tell();
        let Some(s) = &mut self.shown else { return Ok(()) };
        let q = s.window.inner_size();
        if q.width == 0 || q.height == 0 { return Ok(()); }
        let to = match s.surface.get_current_texture() { Ok(t) => t, Err(SurfaceError::OutOfMemory) => return Err("the graphics card is full".into()), Err(_) => { self.sized(); return Ok(()); } };
        let t = self.from.elapsed().as_secs_f32() + 1.0;
        self.p.step(t);
        if !self.called && t > 2.0 { self.called = true; called(&self.p, &s.card); }
        let Some(n) = frame(&mut self.p, &mut s.card, t, s.config.width as f32 / s.config.height as f32)? else {
            drop(to);
            return self.again();
        };
        if let Some(e) = &self.ears { let mut room = [0.0; 640]; e.tell(self.p.heard(&mut room)); }
        if s.card.lost.load(std::sync::atomic::Ordering::Relaxed) { return Ok(()); }
        s.card.play(&self.p.cmd[..n], &to.texture.create_view(&Default::default()));
        s.window.pre_present_notify();
        to.present();
        self.count += 1;
        let since = self.second.elapsed().as_secs_f32();
        if since > 0.5 && self.title.is_none() { s.window.set_title(&format!("Blood of Babylon: {:.0} a second, card {:.2} ms", self.count as f32 / since, s.card.times[7])); self.count = 0; self.second = Instant::now(); }
        Ok(())
    }
}
impl ApplicationHandler for App {
    fn resumed(&mut self, on: &ActiveEventLoop) { if self.shown.is_none() { if let Err(e) = self.open(on) { self.bad = Some(e); on.exit(); } } }
    fn about_to_wait(&mut self, _: &ActiveEventLoop) { if let Some(s) = &self.shown { s.window.request_redraw(); } }
    fn window_event(&mut self, on: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        let Some(s) = &self.shown else { return };
        let (w, h) = (s.config.width as f32, s.config.height as f32);
        match e {
            WindowEvent::CloseRequested => on.exit(),
            WindowEvent::Resized(_) => self.sized(),
            WindowEvent::RedrawRequested => if let Err(e) = self.draw() { self.bad = Some(e); on.exit(); },
            WindowEvent::KeyboardInput { event: KeyEvent { physical_key: PhysicalKey::Code(k), state, repeat, logical_key, text, .. }, .. } => {
                if state == ElementState::Pressed {
                    let mut taken = self.p.key(0, number(&logical_key));
                    for c in text.iter().flat_map(|t| t.chars()).filter(|c| !c.is_control()) { taken |= self.p.key(2, c as u32); }
                    if taken || repeat { return; }
                    self.tapped |= button(k);
                    if k == KeyCode::KeyM { if let Some(e) = &self.ears { e.hush(); } }
                    if k == KeyCode::Escape { self.catch(false); }
                    let Some(s) = &self.shown else { return };
                    if k == KeyCode::F11 { s.window.set_fullscreen(if s.window.fullscreen().is_some() { None } else { Some(Fullscreen::Borderless(None)) }); }
                    self.keys.push(k);
                } else { self.keys.retain(|q| *q != k); self.p.key(1, number(&logical_key)); }
            }
            WindowEvent::Focused(true) => self.near = true,
            WindowEvent::Focused(false) => { self.near = false; self.keys.clear(); (self.mouse, self.buttons, self.owned) = (0, 0, false); self.point(0.0); self.catch(false); }
            WindowEvent::CursorMoved { position: q, .. } => {
                let was = std::mem::replace(&mut self.at, [q.x as f32 / w * 2.0 - 1.0, 1.0 - q.y as f32 / h * 2.0]);
                if !self.point(0.0) && !self.owned && self.mouse != 0 { self.p.drag((self.at[0] - was[0]) * w * 0.0025, (was[1] - self.at[1]) * h * 0.0025, 0.0); }
            }
            WindowEvent::CursorLeft { .. } => if !self.owned { let at = std::mem::replace(&mut self.at, [9.0; 2]); self.point(0.0); self.at = at; },
            WindowEvent::MouseInput { state, button, .. } => {
                let b = match button { MouseButton::Left => 1, MouseButton::Right => 2, _ => return };
                if state == ElementState::Pressed {
                    self.buttons |= b;
                    // a pointer that went down on a label is that label's until it goes up
                    if self.point(0.0) { self.owned = true; return; }
                    self.mouse |= b;
                    self.tapped |= b;
                    if self.w.lock { self.catch(true); }
                } else {
                    self.buttons &= !b;
                    self.point(0.0);
                    if self.owned { self.owned = self.buttons != 0; } else { self.mouse &= !b; }
                }
            }
            WindowEvent::MouseWheel { delta, .. } => { let y = match delta { MouseScrollDelta::LineDelta(_, y) => y, MouseScrollDelta::PixelDelta(q) => q.y as f32 * 0.01 }; if !self.point(y) { self.p.drag(0.0, 0.0, y * 0.1); } }
            _ => {}
        }
    }
    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, e: DeviceEvent) {
        if let (DeviceEvent::MouseMotion { delta }, Some(s), true) = (e, &self.shown, self.locked) { let k = 1000.0 / s.config.height as f32; self.look[0] += delta.0 as f32 * k; self.look[1] -= delta.1 as f32 * k; }
    }
}

fn begin(words: Vec<String>) -> Result<(), String> {
    if words.first().is_some_and(|w| w == "pack") { return game::pack(&words[1..], unseen); }
    let Plan { mut p, w, title, icon } = Plan::read(words)?;
    if w.bench > 0 || w.shot.is_some() { return unseen(&mut p, &w); }
    let ears = if w.sounds.is_empty() { None } else { Some(sound::Ears::open(p.sound.ok_or("the game makes no sound: it has no `_sound_new`")?, w.sounds.clone(), w.quiet)) };
    let mut app = App { ears, pad: pad::Pad::new(), near: true, title, icon, called: false, buttons: 0, tapped: 0, owned: false, locked: false, p, w, shown: None, from: Instant::now(), keys: vec![], mouse: 0, at: [0.0; 2], look: [0.0; 2], was: 0, count: 0, second: Instant::now(), bad: None };
    EventLoop::new().map_err(|e| e.to_string())?.run_app(&mut app).map_err(|e| e.to_string())?;
    app.bad.map_or(Ok(()), Err)
}
/// Whoever plays a packed game sees no lines of text: what went wrong is said in a box.
fn box_(t: &str) {
    use windows::{core::HSTRING, Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR}};
    unsafe { MessageBoxW(None, &HSTRING::from(t), &HSTRING::from("The game cannot go on"), MB_ICONERROR); }
}
fn main() {
    let mut words: Vec<String> = std::env::args().skip(1).collect();
    let beside = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.join("game.json"))).filter(|p| p.exists());
    let given = words.is_empty();
    if let (true, Some(f)) = (given, beside) { words.push(f.to_string_lossy().into_owned()); }
    // a fault that is got over, as when the graphics card goes, is nobody's business
    let done = std::panic::catch_unwind(|| begin(words)).unwrap_or_else(|e| Err(e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or("it broke".into())));
    if let Err(e) = done { eprintln!("{e}"); if given { box_(&e); } std::process::exit(1); }
}
