//! What web/sound.js does for the page: the game's own mixer, bob/sound.blood, runs on the thread of the sound card, and is told what to play in rows of numbers.
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{atomic::{AtomicBool, AtomicU32, Ordering::Relaxed}, Arc, Mutex};
use std::time::Duration;

/// The mixer's exports, `<app>_sound_new` and the rest.
#[derive(Clone, Copy)]
pub struct Calls {
    pub new: unsafe extern "C" fn(f32) -> u64,
    pub add: Option<unsafe extern "C" fn(u64, *const f32, usize)>,
    pub make: Option<unsafe extern "C" fn(u64, u32)>,
    pub tell: unsafe extern "C" fn(u64, *const f32, usize),
    pub render: unsafe extern "C" fn(u64, *mut f32, usize),
}
pub struct Ears { rows: Arc<Mutex<Vec<f32>>>, ready: Arc<AtomicBool>, volume: Arc<AtomicU32> }

impl Ears {
    /// list: a recording's file, or `-` where the program makes the sound itself. All of it happens on a thread of its own: the game does not wait for it, and what is to be heard before is let go.
    pub fn open(calls: Calls, list: Vec<String>, quiet: bool) -> Ears {
        let e = Ears { rows: Default::default(), ready: Default::default(), volume: Arc::new(AtomicU32::new(if quiet { 0f32 } else { 1.0 }.to_bits())) };
        let (rows, ready, volume) = (e.rows.clone(), e.ready.clone(), e.volume.clone());
        std::thread::spawn(move || {
            let takes: Vec<Option<(Vec<f32>, u32)>> = list.iter().map(|f| if f == "-" { None } else { Some(recording(f).unwrap_or_else(|e| { eprintln!("no sound {f}: {e}"); (vec![0.0; 2], 48000) })) }).collect();
            let mut said = String::new();
            loop {
                let broken = Arc::new(AtomicBool::new(false));
                match stream(calls, &takes, &rows, &volume, &ready, &broken) {
                    Ok((stream, name)) => {
                        // until the headphones are pulled out, or others are put in
                        while !broken.load(Relaxed) && cpal::default_host().default_output_device().and_then(|d| d.name().ok()).as_ref() == Some(&name) { std::thread::sleep(Duration::from_secs(1)); }
                        ready.store(false, Relaxed);
                        drop(stream);
                        rows.lock().unwrap().clear();
                    }
                    Err(e) => { if e != said { eprintln!("no sound: {e}"); said = e; } std::thread::sleep(Duration::from_secs(1)); }
                }
            }
        });
        e
    }
    pub fn tell(&self, r: &[f32]) { if self.ready.load(Relaxed) { self.rows.lock().unwrap().extend_from_slice(r); } }
    /// Sound off, or on again.
    pub fn hush(&self) { let v = f32::from_bits(self.volume.load(Relaxed)); self.volume.store(if v > 0.0 { 0f32 } else { 1.0 }.to_bits(), Relaxed); }
}

fn stream(calls: Calls, takes: &[Option<(Vec<f32>, u32)>], rows: &Arc<Mutex<Vec<f32>>>, volume: &Arc<AtomicU32>, ready: &Arc<AtomicBool>, broken: &Arc<AtomicBool>) -> Result<(cpal::Stream, String), String> {
    let device = cpal::default_host().default_output_device().ok_or("nothing to hear it with")?;
    let name = device.name().map_err(|e| e.to_string())?;
    let config = device.default_output_config().map_err(|e| e.to_string())?;
    // Windows mixes in this format; anything else would be converted anyway
    if config.sample_format() != cpal::SampleFormat::F32 { return Err(format!("{name} wants {}", config.sample_format())); }
    let (rate, wide) = (config.sample_rate().0, config.channels() as usize);
    if takes.iter().any(|t| if t.is_some() { calls.add.is_none() } else { calls.make.is_none() }) { return Err("the game takes no recordings, or makes no sounds itself".into()); }
    let mut fresh: Vec<Option<Vec<f32>>> = takes.iter().map(|t| t.as_ref().map(|(s, from)| pace(s, *from, rate))).collect();
    // what Blood gives out belongs to the thread it was given to: so the mixer is made on the sound card's, before the first sound
    let (mut h, ready) = (0, ready.clone());
    let (rows, volume, broken, mut told, mut ears) = (rows.clone(), volume.clone(), broken.clone(), Vec::with_capacity(4096), [0f32; 256]);
    // at: how far what was mixed last has been given out
    let (mut at, mut loud, tells, mut seen, mut most, mut left) = (128, 0f32, std::env::var("BOB_TELL_SOUND").is_ok(), 0, 0f32, 0u32);
    let s = device.build_output_stream(&config.into(), move |out: &mut [f32], _: &_| {
        if h == 0 {
            h = unsafe { (calls.new)(rate as f32) };
            for (i, t) in std::mem::take(&mut fresh).into_iter().enumerate() { match (t, calls.add, calls.make) { (Some(s), Some(add), _) => unsafe { add(h, s.as_ptr(), s.len()) }, (None, _, Some(make)) => unsafe { make(h, i as u32) }, _ => {} } }
            ready.store(true, Relaxed);
        }
        // the game holds it only while it writes a few numbers; if it does just now, they are heard a hundredth of a second later
        if let Ok(mut r) = rows.try_lock() { std::mem::swap(&mut *r, &mut told); }
        if !told.is_empty() { unsafe { (calls.tell)(h, told.as_ptr(), told.len()) }; left += told.len() as u32 / 10; told.clear(); }
        let to = f32::from_bits(volume.load(Relaxed));
        for q in out.chunks_exact_mut(wide) {
            if at == 128 { unsafe { (calls.render)(h, ears.as_mut_ptr(), 256) }; at = 0; }
            loud += (to - loud) * 0.002;
            let (l, r) = (ears[at], ears[at + 128]);
            at += 1;
            most = most.max(l.abs()).max(r.abs());
            if wide == 1 { q[0] = (l + r) * 0.5 * loud; } else { q.fill(0.0); (q[0], q[1]) = (l * loud, r * loud); }
        }
        seen += out.len() / wide;
        if tells && seen > rate as usize { eprintln!("sound: {rate} a second, {wide} speakers, {left} rows, loudest {most:.3}"); (seen, most, left) = (0, 0.0, 0); }
    }, move |_| broken.store(true, Relaxed), None).map_err(|e| e.to_string())?;
    s.play().map_err(|e| e.to_string())?;
    Ok((s, name))
}
/// A recording at the sound card's own pace, by a curve through the four samples nearest to each.
fn pace(s: &[f32], from: u32, to: u32) -> Vec<f32> {
    if from == to { return s.to_vec(); }
    let (k, n) = (from as f64 / to as f64, s.len());
    let q = |i: isize| s[i.clamp(0, n as isize - 1) as usize];
    (0..(n as f64 / k) as usize).map(|i| {
        let p = i as f64 * k;
        let (j, t) = (p as isize, p.fract() as f32);
        let (a, b, c, d) = (q(j - 1), q(j), q(j + 1), q(j + 2));
        b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
    }).collect()
}
/// mp3, ogg, wav, flac, m4a: as one channel, and its samples a second.
fn recording(path: &str) -> Result<(Vec<f32>, u32), String> {
    use symphonia::core::{audio::SampleBuffer, codecs::DecoderOptions, errors::Error, io::MediaSourceStream, probe::Hint};
    let mut hint = Hint::new();
    if let Some(e) = std::path::Path::new(path).extension().and_then(|e| e.to_str()) { hint.with_extension(e); }
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut f = symphonia::default::get_probe().format(&hint, MediaSourceStream::new(Box::new(file), Default::default()), &Default::default(), &Default::default()).map_err(|e| e.to_string())?.format;
    let track = f.default_track().ok_or("there is nothing in it")?;
    let (id, mut rate) = (track.id, track.codec_params.sample_rate.unwrap_or(48000));
    let mut d = symphonia::default::get_codecs().make(&track.codec_params, &DecoderOptions::default()).map_err(|e| e.to_string())?;
    let mut o = vec![];
    while let Ok(p) = f.next_packet() {
        if p.track_id() != id { continue; }
        match d.decode(&p) {
            Ok(a) => {
                let (wide, n) = (a.spec().channels.count().max(1), a.frames());
                rate = a.spec().rate;
                if n == 0 { continue; }
                let mut b = SampleBuffer::<f32>::new(a.capacity() as u64, *a.spec());
                b.copy_interleaved_ref(a);
                o.extend(b.samples().chunks_exact(wide).map(|q| q.iter().sum::<f32>() / wide as f32));
            }
            Err(Error::DecodeError(_)) => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    if o.is_empty() { Err("there is nothing in it".into()) } else { Ok((o, rate)) }
}
