//! What a game is begun with: from words on the command line, or from a file beside it, game.json, which says what its page would say to play() and run() in web/game.js:
//!   { "app": "game",            the word its exports begin with
//!     "build": ".",             where its source is, for --build and pack; "." is beside this file
//!     "game": "game.dll",       what is built, if it goes by another name
//!     "begin": "game_new", "files": ["hero.glb", {"text": "hero.glb"}, {"font": "system-ui"}, {"sky": "sky/dusk"}, ["a.glb", "b.glb"]], "args": [3],
//!     "sounds": [null, "shot.ogg"], "title": "My game", "icon": "icon.png", "size": [1280, 720], "full": true, "lock": true,
//!     "also": ["levels"] }      files and folders that are asked for later than at the start, for pack
//! Everything lies beside or below it.
use crate::{around, disk, font, program::{Given, Program}};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone)]
pub struct Wish { pub base: String, pub vulkan: bool, pub free: bool, pub full: bool, pub size: (u32, u32), pub bench: u32, pub shot: Option<String>, pub time: f32, pub lock: bool, pub sounds: Vec<String>, pub quiet: bool }
/// title, icon: if it has them.
pub struct Plan { pub p: Program, pub w: Wish, pub title: Option<String>, pub icon: Option<String> }

/// What is handed to the program, and files it will ask for by name that are made here.
#[derive(Default)]
struct Bag { given: Vec<Given>, made: Vec<(String, Vec<u8>)>, fonts: usize, skies: usize }
impl Bag {
    /// One file, as the page names it.
    fn one(&mut self, v: &Value, base: &str) -> Result<Vec<u8>, String> {
        Ok(if let Some(f) = v.as_str() {
            let (b, opened) = disk::model(f, base, disk::read(&format!("{base}{f}"))?)?;
            if opened { self.made.push((f.into(), b.clone())); }
            b
        } else if let Some(t) = v["text"].as_str() { t.as_bytes().to_vec() }
        else if !v["sky"].is_null() { let f = around::sky(v, self.skies, base)?; self.skies += 1; self.made.push(f.clone()); f.1 }
        else if !v["font"].is_null() || !v["icons"].is_null() { let f = font::font(&v.to_string(), self.fonts, base)?; self.fonts += 1; self.made.push(f.clone()); f.1 }
        else if let Value::Array(a) = v {
            // many as one: how many, where each begins and how long it is, then the files; see `bob.parcel`
            let all = a.iter().map(|v| self.one(v, base)).collect::<Result<Vec<_>, _>>()?;
            let (mut o, mut at) = ((all.len() as u32).to_le_bytes().to_vec(), 4 + 8 * all.len());
            for b in &all { o.extend((at as u32).to_le_bytes()); o.extend((b.len() as u32).to_le_bytes()); at += b.len().next_multiple_of(4); }
            for b in &all { o.extend(b); o.resize(o.len().next_multiple_of(4), 0); }
            o
        } else { return Err(format!("what file is {v}?")) })
    }
    fn file(&mut self, v: &Value, base: &str) -> Result<(), String> { let b = self.one(v, base)?; self.given.push(Given::File(b)); Ok(()) }
}

fn described(path: &str) -> Result<(Value, String), String> {
    let d: Value = serde_json::from_slice(&std::fs::read(path).map_err(|e| format!("{path}: {e}"))?).map_err(|e| format!("{path}: {e}"))?;
    if d["app"].as_str().is_none() { return Err(format!("{path} does not say \"app\", the word the game's exports begin with")); }
    let dir = Path::new(path).parent().map_or(String::new(), |p| p.to_string_lossy().replace('\\', "/"));
    Ok((d, if dir.is_empty() { dir } else { dir + "/" }))
}
fn library(d: &Value, dir: &str) -> String { format!("{dir}{}", d["game"].as_str().map_or_else(|| format!("{}.dll", d["app"].as_str().unwrap()), str::to_string)) }
/// Has Blood build it, from the folder above it that holds the whole.
fn build(d: &Value, dir: &str) -> Result<(), String> {
    let from = d["build"].as_str().ok_or("game.json does not say where its source is: \"build\"")?;
    let full = |p: &str| std::path::absolute(p).map_err(|e| format!("{p}: {e}"));
    let (from, to) = (full(&format!("{dir}{from}"))?, full(&library(d, dir))?);
    let from: PathBuf = from.components().filter(|c| !matches!(c, std::path::Component::CurDir)).collect();
    let root = from.ancestors().filter(|p| p.join("workspace.blood").exists()).next().or_else(|| from.ancestors().filter(|p| p.join("package.blood").exists()).last()).ok_or(format!("no workspace.blood or package.blood at or above {}", from.display()))?;
    let what = from.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
    let blood = std::env::var("BLOOD").unwrap_or("blood".into());
    let mut c = Command::new(&blood);
    c.arg("build");
    if !what.is_empty() { c.arg(&what); }
    let done = c.args(["--release", "--emit", "cdylib", "-o"]).arg(&to).current_dir(root).output().map_err(|e| format!("cannot run {blood}: {e}. Put Blood's bin folder on PATH, or say where blood.exe is in BLOOD"))?;
    if done.status.success() { Ok(()) } else { Err(format!("{}{}", String::from_utf8_lossy(&done.stdout), String::from_utf8_lossy(&done.stderr))) }
}

impl Plan {
    pub fn read(words: Vec<String>) -> Result<Plan, String> {
        let mut a = words.into_iter().peekable();
        let first = a.next().ok_or("bob game.json [--build], bob pack game.json folder, or bob game.dll game [--begin game_new] [--file a.glb] [--text words] [--number 3] [--font system-ui] [--sky sky/dusk] [--sound shot.ogg]; with any: [--quiet] [--base dir/] [--lock] [--full] [--dx12] [--free] [--size 1280x720] [--bench 600] [--shot out.png] [--time 30]")?;
        let mut w = Wish { base: String::new(), vulkan: true, free: false, full: false, size: (1280, 720), bench: 0, shot: None, time: 30.0, lock: false, sounds: vec![], quiet: false };
        let (mut bag, mut title, mut icon) = (Bag::default(), None, None);
        let (path, app, mut begin) = if first.ends_with(".json") {
            let (d, dir) = described(&first)?;
            if a.peek().is_some_and(|k| k == "--build") { a.next(); build(&d, &dir)?; }
            w.base = dir.clone();
            let list = |k: &str| d[k].as_array().cloned().unwrap_or_default();
            for f in list("files") { bag.file(&f, &w.base)?; }
            for n in list("args") { bag.given.push(Given::Number(n.as_u64().ok_or(format!("\"args\" are whole numbers, not {n}"))? as u32)); }
            w.sounds = list("sounds").iter().map(|s| s.as_str().map_or("-".into(), |s| format!("{dir}{s}"))).collect();
            if let Some([x, y]) = d["size"].as_array().map(|s| [0, 1].map(|i| s.get(i).and_then(|v| v.as_u64()).unwrap_or(0) as u32)) { if x > 0 && y > 0 { w.size = (x, y); } }
            (w.full, w.lock) = (d["full"] == true, d["lock"] == true);
            title = d["title"].as_str().map(str::to_string);
            icon = d["icon"].as_str().map(|f| format!("{dir}{f}"));
            let app = d["app"].as_str().unwrap().to_string();
            (library(&d, &dir), app.clone(), d["begin"].as_str().map_or(format!("{app}_new"), str::to_string))
        } else { let app = a.next().ok_or("bob game.dll wants the word the game's exports begin with")?; (first, app.clone(), format!("{app}_new")) };
        while let Some(k) = a.next() {
            let mut v = || a.next().ok_or(format!("{k} wants something after it"));
            let bad = |e: &dyn std::fmt::Display| format!("{k}: {e}");
            let object = |t: String, k: &str| if t.trim_start().starts_with('{') { serde_json::from_str(&t).map_err(|e| format!("--{k}: {e}")) } else if k == "font" { Ok(json!({ "font": t.split(',').map(str::trim).collect::<Vec<_>>() })) } else { Ok(json!({ "sky": t })) };
            match k.as_str() {
                "--begin" => begin = v()?, "--text" => bag.given.push(Given::File(v()?.into_bytes())), "--number" => bag.given.push(Given::Number(v()?.parse().map_err(|e| bad(&e))?)),
                "--file" => bag.file(&Value::String(v()?), &w.base)?, "--font" => bag.file(&object(v()?, "font")?, &w.base)?, "--sky" => bag.file(&object(v()?, "sky")?, &w.base)?,
                "--sound" => { let f = v()?; w.sounds.push(if f == "-" { f } else { format!("{}{f}", w.base) }) }
                "--quiet" => w.quiet = true, "--lock" => w.lock = true, "--full" => w.full = true,
                "--base" => w.base = v()?, "--dx12" => w.vulkan = false, "--free" => w.free = true, "--shot" => w.shot = Some(v()?), "--bench" => w.bench = v()?.parse().map_err(|e| bad(&e))?, "--time" => w.time = v()?.parse().map_err(|e| bad(&e))?,
                "--size" => { let s = v()?; let (x, y) = s.split_once('x').ok_or(format!("{k}: like 1280x720"))?; w.size = (x.parse().map_err(|e| bad(&e))?, y.parse().map_err(|e| bad(&e))?) }
                o => return Err(format!("what is {o}?")),
            }
        }
        let mut p = Program::load(&path, &app, &begin, &bag.given, 24_000_000)?;
        p.made = bag.made.into_iter().collect();
        Ok(Plan { p, w, title, icon })
    }
}

/// A folder that can be given away. The game is built, played for a second without a window, and every file it asked for meanwhile goes along.
pub fn pack(words: &[String], play: fn(&mut Program, &Wish) -> Result<(), String>) -> Result<(), String> {
    let [from, to] = words else { return Err("bob pack game.json folder".into()) };
    let (mut d, dir) = described(from)?;
    if !d["build"].is_null() { build(&d, &dir)?; }
    let mut plan = Plan::read(vec![from.clone(), "--bench".into(), "60".into()])?;
    play(&mut plan.p, &plan.w)?;
    for s in plan.w.sounds.iter().filter(|s| *s != "-") { crate::sound::needs(s)?; }
    if let Some(i) = &plan.icon { disk::read(i)?; }
    for f in d["also"].as_array().into_iter().flatten().filter_map(|f| f.as_str()) { walk(Path::new(&format!("{dir}{f}")))?; }
    let (to, home) = (Path::new(to), std::path::absolute(if dir.is_empty() { "." } else { &dir }).map_err(|e| e.to_string())?);
    let put = |b: &[u8], at: &Path| -> Result<(), String> { let at = to.join(at); let e = |e: std::io::Error| format!("{}: {e}", at.display()); std::fs::create_dir_all(at.parent().unwrap()).map_err(e)?; std::fs::write(&at, b).map_err(e) };
    let (mut n, mut size) = (0, 0);
    for f in disk::READ.lock().unwrap().iter() {
        let full = std::path::absolute(f).map_err(|e| e.to_string())?;
        // by the same name it must be found there as well
        if f.to_string_lossy().strip_prefix(&dir).is_none_or(|n| n.contains("..")) { return Err(format!("{} does not lie beside or below {from}: it cannot go along", f.display())); }
        let at = full.strip_prefix(&home).map_err(|_| format!("{} is not below {}", full.display(), home.display()))?;
        let b = std::fs::read(f).map_err(|e| format!("{}: {e}", f.display()))?;
        put(&b, at)?;
        (n, size) = (n + 1, size + b.len());
    }
    let app = d["app"].as_str().unwrap().to_string();
    let game = std::fs::read(library(&d, &dir)).map_err(|e| e.to_string())?;
    // not every Windows has it, and it may be given along
    if game.windows(16).any(|w| w.eq_ignore_ascii_case(b"VCRUNTIME140.dll")) { let f = std::env::var("SystemRoot").unwrap_or("C:/Windows".into()) + "/System32/vcruntime140.dll"; put(&std::fs::read(&f).map_err(|e| format!("{f}: {e}"))?, Path::new("vcruntime140.dll"))?; }
    put(&game, Path::new(&format!("{app}.dll")))?;
    let name: String = plan.title.as_deref().unwrap_or(&app).chars().filter(|c| !r#"\/:*?"<>|"#.contains(*c)).collect();
    for k in ["build", "also"] { d.as_object_mut().unwrap().remove(k); }
    d["game"] = format!("{app}.dll").into();
    if d["title"].is_null() { d["title"] = app.clone().into(); }
    put(serde_json::to_string_pretty(&d).unwrap().as_bytes(), Path::new("game.json"))?;
    let exe = to.join(format!("{}.exe", name.trim()));
    let mut b = std::fs::read(std::env::current_exe().map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    // one number in its head says that it is a program with a window: none for text opens beside it
    let head = u32::from_le_bytes(b[0x3c..0x40].try_into().unwrap()) as usize;
    b[head + 24 + 68] = 2;
    std::fs::write(&exe, &b).map_err(|e| format!("{}: {e}", exe.display()))?;
    if let Some(i) = &plan.icon { dressed(&exe, i)?; }
    println!("{}: the game and {n} files beside it, {:.1} MB in all", exe.display(), (size + b.len()) as f64 / 1e6);
    Ok(())
}
fn walk(p: &Path) -> Result<(), String> {
    if !p.is_dir() { return disk::read(&p.to_string_lossy()).map(|_| ()); }
    for e in std::fs::read_dir(p).map_err(|e| format!("{}: {e}", p.display()))? { walk(&e.map_err(|e| e.to_string())?.path())?; }
    Ok(())
}
/// Puts a picture on the .exe, in the sizes Windows shows.
fn dressed(exe: &Path, icon: &str) -> Result<(), String> {
    use windows::{core::{HSTRING, PCWSTR}, Win32::System::LibraryLoader::{BeginUpdateResourceW, EndUpdateResourceW, UpdateResourceW}};
    let i = image::load_from_memory(&disk::read(icon)?).map_err(|e| format!("{icon}: {e}"))?;
    let sizes = [16u32, 32, 48, 256];
    let mut all = vec![0u8, 0, 1, 0, sizes.len() as u8, 0];
    let bad = |e: windows::core::Error| format!("{}: {}", exe.display(), e.message());
    unsafe {
        let h = BeginUpdateResourceW(&HSTRING::from(exe.as_os_str()), false).map_err(bad)?;
        for (k, &s) in sizes.iter().enumerate() {
            let mut b = std::io::Cursor::new(vec![]);
            i.resize_exact(s, s, image::imageops::FilterType::Lanczos3).into_rgba8().write_to(&mut b, image::ImageFormat::Png).map_err(|e| e.to_string())?;
            let b = b.into_inner();
            all.extend([s as u8, s as u8, 0, 0, 1, 0, 32, 0]);
            all.extend((b.len() as u32).to_le_bytes());
            all.extend((k as u16 + 1).to_le_bytes());
            UpdateResourceW(h, PCWSTR(3 as _), PCWSTR((k + 1) as _), 1033, Some(b.as_ptr() as _), b.len() as u32).map_err(bad)?;
        }
        UpdateResourceW(h, PCWSTR(14 as _), PCWSTR(1 as _), 1033, Some(all.as_ptr() as _), all.len() as u32).map_err(bad)?;
        EndUpdateResourceW(h, false).map_err(bad)
    }
}
