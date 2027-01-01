//! A gamepad, by way of XInput, which every Windows has: the sticks and buttons web/game.js reads, for the same things.
use std::time::{Duration, Instant};

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct State { packet: u32, buttons: u16, left: u8, right: u8, lx: i16, ly: i16, rx: i16, ry: i16 }
type Get = unsafe extern "system" fn(u32, *mut State) -> u32;
/// What the pad says: where to go, how far to look, and what is held, see BUTTONS in web/game.js.
#[derive(Default, Debug, PartialEq, Clone, Copy)]
pub struct Said { pub go: [f32; 2], pub look: [f32; 2], pub held: u32 }
pub struct Pad { get: Option<Get>, _library: Option<libloading::Library>, which: Option<u32>, next: u32, asked: Instant }

impl Pad {
    pub fn new() -> Pad {
        let library = ["xinput1_4.dll", "xinput9_1_0.dll"].iter().find_map(|n| unsafe { libloading::Library::new(n).ok() });
        Pad { get: library.as_ref().and_then(|l| unsafe { l.get::<Get>(b"XInputGetState\0").ok().map(|f| *f) }), _library: library, which: None, next: 0, asked: Instant::now() }
    }
    pub fn read(&mut self) -> Said {
        let Some(get) = self.get else { return Said::default() };
        let mut s = State::default();
        if let Some(k) = self.which { if unsafe { get(k, &mut s) } == 0 { return said(&s); } self.which = None; }
        // asking for one that is not there takes long: one of the four now and then
        if self.asked.elapsed() > Duration::from_millis(500) {
            self.asked = Instant::now();
            self.next = (self.next + 1) % 4;
            if unsafe { get(self.next, &mut s) } == 0 { self.which = Some(self.next); return said(&s); }
        }
        Said::default()
    }
}
fn said(s: &State) -> Said {
    let free = |v: i16| { let v = (v as f32 / 32767.0).max(-1.0); if v.abs() < 0.15 { 0.0 } else { v } };
    let on = |b: u16, v: u32| if s.buttons & b != 0 { v } else { 0 };
    // A jumps, X and Y use, B and the left shoulder run, Menu pauses; the right trigger or shoulder is the main button, the left trigger the other
    Said { go: [free(s.lx), free(s.ly)], look: [free(s.rx) * 16.0, free(s.ry) * 16.0], held: on(0x1000, 4) | on(0x4000 | 0x8000, 8) | on(0x2000 | 0x0100, 16) | on(0x0010, 32) | on(0x0200, 1) | if s.right > 30 { 1 } else { 0 } | if s.left > 30 { 2 } else { 0 } }
}
#[test]
fn sticks_and_buttons() {
    assert_eq!(said(&State { lx: 2000, ly: 32767, rx: -32768, buttons: 0x1000 | 0x4000, left: 255, ..Default::default() }), Said { go: [0.0, 1.0], look: [-16.0, 0.0], held: 4 | 8 | 2 });
    assert_eq!(said(&State::default()), Said::default());
}
