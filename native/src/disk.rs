//! Everything read from the disk goes through here: so it is known what a game needs, and what was squeezed for the road is opened once and kept open.
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{atomic::{AtomicUsize, Ordering}, Mutex};

/// Every file there was need of.
pub static READ: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());
pub fn read(path: &str) -> Result<Vec<u8>, String> {
    let b = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    READ.lock().unwrap().insert(path.into());
    Ok(b)
}
/// Does a list on all of the processor, each in its place.
pub fn spread<A: Sync, B: Send>(all: &[A], f: impl Fn(&A) -> B + Sync) -> Vec<B> {
    let (next, done) = (AtomicUsize::new(0), Mutex::new(Vec::with_capacity(all.len())));
    let n = std::thread::available_parallelism().map_or(4, |n| n.get().saturating_sub(1).clamp(1, 16)).min(all.len());
    std::thread::scope(|s| for _ in 0..n { s.spawn(|| { let mut mine = vec![]; loop { let i = next.fetch_add(1, Ordering::Relaxed); let Some(a) = all.get(i) else { break }; mine.push((i, f(a))); } done.lock().unwrap().extend(mine); }); });
    let mut o = done.into_inner().unwrap();
    o.sort_by_key(|q| q.0);
    o.into_iter().map(|q| q.1).collect()
}

/// What a model file is to Blood: itself, or made plain first. Whether it was.
pub fn model(name: &str, base: &str, b: Vec<u8>) -> Result<(Vec<u8>, bool), String> {
    let glb = b.len() > 28 && b.starts_with(b"glTF");
    if !glb && !(b.first() == Some(&b'{') && name.ends_with(".gltf")) { return Ok((b, false)); }
    let has = |t: &[u8], what: &[u8]| t.windows(what.len()).any(|w| w == what);
    let text = if glb { b.get(20..20 + u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize).ok_or(format!("{name} is cut short"))? } else { &b[..] };
    if glb && !has(text, b"_compression\"") && !has(text, b"\"data:") { return Ok((b, false)); }
    // what lies beside it counts too: it may change by itself
    let (d, mut mark) = (serde_json::from_slice::<Value>(text).map_err(|e| format!("{name}: {e}"))?, hash(&b, 0));
    let dir = Path::new(name).parent().map_or(String::new(), |p| if p.as_os_str().is_empty() { String::new() } else { format!("{}/", p.display()) });
    for q in d["buffers"].as_array().into_iter().flatten() { if let Some(u) = q["uri"].as_str().filter(|u| !u.starts_with("data:")) { mark = hash(&read(&format!("{base}{dir}{u}"))?, mark); } }
    Ok((opened(&format!("{base}{name}"), &b, mark, base, "glb")?, true))
}
/// A KTX2 picture as the graphics card takes it, see native/prepare.mjs.
pub fn ktx2(name: &str, base: &str, b: &[u8]) -> Result<Vec<u8>, String> { opened(name, b, hash(b, 0), base, "bct") }

/// Draco, meshopt and KTX2 make downloads small; on a disk they would only cost time at every start. So the page's own decoders open each file once, by way of node, and what comes of it lies in `prepared/` from then on. A game that is packed takes that along and needs no node.
fn opened(name: &str, b: &[u8], mark: u64, base: &str, kind: &str) -> Result<Vec<u8>, String> {
    let to = format!("{base}prepared/{mark:016x}.{kind}");
    if let Ok(b) = read(&to) { return Ok(b); }
    let tool = ["native/prepare.mjs".into(), std::env::var("BOB_HOME").unwrap_or_default() + "/native/prepare.mjs", concat!(env!("CARGO_MANIFEST_DIR"), "/prepare.mjs").to_string()].into_iter().find(|p| Path::new(p).exists()).ok_or(format!("{name} is squeezed and {to} is not there: pack the game, or set BOB_HOME to where bob is"))?;
    let io = |e: std::io::Error| format!("{to}: {e}");
    std::fs::create_dir_all(format!("{base}prepared")).map_err(io)?;
    let (from, half) = (format!("{to}.from{}", std::process::id()), format!("{to}.half{}", std::process::id()));
    let from = if kind == "glb" { name.to_string() } else { std::fs::write(&from, b).map_err(io)?; from };
    let done = std::process::Command::new("node").args([&tool, &from, &half, kind]).output();
    if kind != "glb" { let _ = std::fs::remove_file(&from); }
    let done = done.map_err(|e| format!("{name} is squeezed: opening it the first time takes node, which is not there ({e})"))?;
    if !done.status.success() { return Err(format!("cannot open {name}: {}", String::from_utf8_lossy(&done.stderr).trim())); }
    std::fs::rename(&half, &to).map_err(io)?;
    read(&to)
}
fn hash(b: &[u8], from: u64) -> u64 { b.iter().fold(0xcbf29ce484222325 ^ from, |h, &v| (h ^ v as u64).wrapping_mul(0x100000001b3)) }
