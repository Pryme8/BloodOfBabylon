//! The Blood program: a library with the very exports the page calls, `<app>_new`, `_start`, `_size`, `_move`, `_frame`.
use libloading::Library;
use std::ffi::c_void;

pub struct Program {
    // never let go of: Blood's own threads may still stand in it when all else is over
    _library: std::mem::ManuallyDrop<Library>,
    pub h: u64,
    app: String,
    start: unsafe extern "C" fn(u64, *mut u8, usize) -> u32,
    move_: unsafe extern "C" fn(u64, f32),
    frame: unsafe extern "C" fn(u64, f32, f32, *mut u32, usize, *mut f32, usize) -> u32,
    size: Option<unsafe extern "C" fn(u64, u32, u32)>,
    again: Option<unsafe extern "C" fn(u64)>,
    drag: Option<unsafe extern "C" fn(u64, f32, f32, f32)>,
    input: Option<unsafe extern "C" fn(u64, f32, f32, f32, f32, f32, f32, u32, u32)>,
    point: Option<unsafe extern "C" fn(u64, f32, f32, u32, f32) -> u32>,
    touch: Option<unsafe extern "C" fn(u64, f32, f32, u32, f32, f32) -> u32>,
    key: Option<unsafe extern "C" fn(u64, u32, u32) -> u32>,
    heard: Option<unsafe extern "C" fn(u64, *mut f32, usize) -> u32>,
    /// Its mixer, if it has one.
    pub sound: Option<crate::sound::Calls>,
    /// Files made here and not read: fonts.
    pub made: std::collections::HashMap<String, Vec<u8>>,
    trap: Option<unsafe extern "C" fn() -> i32>,
    pub cmd: Vec<u32>,
    /// how many numbers a frame may send
    pub room: usize,
}

/// What a program is begun with: the bytes of a file, or a number.
pub enum Given { File(Vec<u8>), Number(u32) }

impl Program {
    /// begin: the function that starts it. words: how many numbers a frame may send.
    pub fn load(path: &str, app: &str, begin: &str, given: &[Given], room: usize) -> Result<Program, String> {
        unsafe {
            let library = Library::new(path).map_err(|e| format!("cannot load {path}: {e}"))?;
            let missing = |n: &str| format!("{path} has no {n}");
            macro_rules! need { ($n:expr) => { { let n = $n; *library.get(n.as_bytes()).map_err(|_| missing(&n))? } } }
            macro_rules! may { ($n:expr) => { library.get($n.as_bytes()).ok().map(|f| *f) } }
            let f: *const c_void = need!(begin.to_string());
            // every argument, a place, a length or a number, is one register wide
            let a: Vec<u64> = given.iter().flat_map(|g| match g { Given::File(b) => vec![b.as_ptr() as u64, b.len() as u64], Given::Number(n) => vec![*n as u64] }).collect();
            if a.len() > 16 { return Err("too many arguments".into()); }
            let g = |i: usize| a.get(i).copied().unwrap_or(0);
            // more than are asked for do no harm: the caller cleans up
            type Begin = unsafe extern "C" fn(u64, u64, u64, u64, u64, u64, u64, u64, u64, u64, u64, u64, u64, u64, u64, u64) -> u64;
            let f: Begin = std::mem::transmute(f);
            let h = f(g(0), g(1), g(2), g(3), g(4), g(5), g(6), g(7), g(8), g(9), g(10), g(11), g(12), g(13), g(14), g(15));
            let p = Program {
                h, app: app.into(), start: need!(format!("{app}_start")), move_: need!(format!("{app}_move")), frame: need!(format!("{app}_frame")),
                size: may!(format!("{app}_size")), again: may!(format!("{app}_again")), drag: may!(format!("{app}_drag")), input: may!(format!("{app}_input")), trap: may!("blood_last_trap_code"),
                // what is under the pointer is asked of `_point` only by games that take `_input` too, see web/game.js; the demos have a `_touch`
                point: may!(format!("{app}_input")).and_then(|_: *const c_void| may!(format!("{app}_point"))), touch: may!(format!("{app}_touch")), key: may!(format!("{app}_key")), heard: may!(format!("{app}_heard")),
                sound: match (may!(format!("{app}_sound_new")), may!(format!("{app}_sound_tell")), may!(format!("{app}_sound_render"))) { (Some(new), Some(tell), Some(render)) => Some(crate::sound::Calls { new, tell, render, add: may!(format!("{app}_sound_add")), make: may!(format!("{app}_sound_make")) }), _ => None },
                made: Default::default(),
                cmd: vec![0; 65536], room, _library: std::mem::ManuallyDrop::new(library),
            };
            p.check("the beginning")?;
            Ok(p)
        }
    }
    fn check(&self, at: &str) -> Result<(), String> {
        let code = self.trap.map_or(0, |f| unsafe { f() });
        if code != 0 { Err(format!("{} stopped with trap {code} in {at}", self.app)) } else { Ok(()) }
    }
    /// What the scene is made of.
    pub fn text(&self) -> Result<serde_json::Value, String> {
        let mut b = vec![0u8; 1 << 22];
        let mut n = unsafe { (self.start)(self.h, b.as_mut_ptr(), b.len()) } as usize;
        if n > b.len() { b = vec![0; n]; n = unsafe { (self.start)(self.h, b.as_mut_ptr(), b.len()) } as usize; }
        self.check("start")?;
        serde_json::from_slice(&b[..n.min(b.len())]).map_err(|e| format!("the scene's text is broken: {e}"))
    }
    pub fn step(&self, t: f32) { unsafe { (self.move_)(self.h, t) } }
    /// One list of commands; how many words it has.
    pub fn list(&mut self, t: f32, wide: f32, data: &mut [f32]) -> Result<usize, String> {
        let n = unsafe { (self.frame)(self.h, t, wide, self.cmd.as_mut_ptr(), self.cmd.len(), data.as_mut_ptr(), data.len()) } as usize;
        if n == 0 { self.check("a frame")?; }
        Ok(n)
    }
    pub fn resized(&self, w: u32, h: u32) { if let Some(f) = self.size { unsafe { f(self.h, w, h) } } }
    /// Everything is to be sent once more; whether the program knows how.
    pub fn again(&self) -> bool { if let Some(f) = self.again { unsafe { f(self.h) }; true } else { false } }
    /// Any other of its exports, with numbers.
    pub fn call(&self, name: &str, n: &[u32]) {
        let g = |i: usize| n.get(i).copied().unwrap_or(0);
        match unsafe { self._library.get::<unsafe extern "C" fn(u64, u32, u32, u32)>(name.as_bytes()) } { Ok(f) => unsafe { f(self.h, g(0), g(1), g(2)) }, Err(_) => eprintln!("there is no {name}") }
    }
    /// Where the pointer is; whether a label has it.
    pub fn point(&self, at: [f32; 2], held: u32, wheel: f32, wide: f32) -> bool {
        unsafe { match (self.point, self.touch) { (Some(f), _) => f(self.h, at[0], at[1], held, wheel) != 0, (_, Some(f)) => f(self.h, at[0], at[1], held, wheel, wide) != 0, _ => false } }
    }
    /// what: 0 a key went down, 1 up, 2 a character was typed; whether a label had it.
    pub fn key(&self, what: u32, key: u32) -> bool { self.key.is_some_and(|f| unsafe { f(self.h, what, key) != 0 }) }
    /// What is to be heard since the last time.
    pub fn heard<'a>(&self, room: &'a mut [f32]) -> &'a [f32] { let n = self.heard.map_or(0, |f| unsafe { f(self.h, room.as_mut_ptr(), room.len()) }) as usize; &room[..n.min(room.len())] }
    pub fn drag(&self, turn: f32, tilt: f32, near: f32) { if let Some(f) = self.drag { unsafe { f(self.h, turn, tilt, near) } } }
    #[allow(clippy::too_many_arguments)]
    pub fn input(&self, go: [f32; 2], aim: [f32; 2], look: [f32; 2], held: u32, pressed: u32) { if let Some(f) = self.input { unsafe { f(self.h, go[0], go[1], aim[0], aim[1], look[0], look[1], held, pressed) } } }
}
