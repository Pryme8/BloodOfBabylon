//! A film on a surface, silent and over and over: Windows opens it, on a thread of its own, and each of its pictures goes to the graphics card once.
use std::sync::{atomic::{AtomicBool, Ordering::Relaxed}, mpsc, Arc, Mutex};
use std::time::{Duration, Instant};
use windows::core::{GUID, HSTRING, PROPVARIANT};
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

pub struct Film { pub size: (u32, u32), fresh: Arc<Mutex<Option<Vec<u8>>>>, over: Arc<AtomicBool> }
impl Drop for Film { fn drop(&mut self) { self.over.store(true, Relaxed); } }
impl Film {
    pub fn open(path: &str) -> Result<Film, String> {
        let _ = crate::disk::READ.lock().unwrap().insert(path.into());
        let (fresh, over): (Arc<Mutex<Option<Vec<u8>>>>, Arc<AtomicBool>) = Default::default();
        let (said, hear) = mpsc::channel();
        let (path_, mine, end) = (path.to_string(), fresh.clone(), over.clone());
        std::thread::spawn(move || unsafe {
            let (reader, w, h, row) = match reader(&path_) { Ok(r) => r, Err(e) => { let _ = said.send(Err(format!("cannot play {path_}: {}", e.message()))); return; } };
            let _ = said.send(Ok((w, h)));
            let mut from = Instant::now();
            while !end.load(Relaxed) {
                let (mut flags, mut when, mut sample) = (0, 0, None);
                if reader.ReadSample(VIDEO, 0, None, Some(&mut flags), Some(&mut when), Some(&mut sample)).is_err() { return; }
                if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 { if reader.SetCurrentPosition(&GUID::zeroed(), &PROPVARIANT::from(0i64)).is_err() { return; } from = Instant::now(); continue; }
                let Some(sample) = sample else { continue };
                let Ok(b) = sample.ConvertToContiguousBuffer() else { continue };
                let (mut at, mut long) = (std::ptr::null_mut(), 0);
                if b.Lock(&mut at, None, Some(&mut long)).is_err() { continue; }
                let s = std::slice::from_raw_parts(at, long as usize);
                let mut o = Vec::with_capacity((w * h * 4) as usize);
                for y in 0..h as usize {
                    // a negative row: the lowest comes first
                    let k = (if row < 0 { h as usize - 1 - y } else { y }) * row.unsigned_abs() as usize;
                    if let Some(r) = s.get(k..k + w as usize * 4) { for q in r.chunks_exact(4) { o.extend([q[2], q[1], q[0], 255]); } }
                }
                let _ = b.Unlock();
                let due = Duration::from_nanos(when.max(0) as u64 * 100);
                let now = from.elapsed();
                if due > now { std::thread::sleep((due - now).min(Duration::from_secs(1))); } else if now - due > Duration::from_millis(500) { from = Instant::now() - due; }
                if o.len() == (w * h * 4) as usize { *mine.lock().unwrap() = Some(o); }
            }
        });
        let size = hear.recv().map_err(|_| format!("cannot play {path}"))??;
        Ok(Film { size, fresh, over })
    }
    /// Its picture, if there is one that was not taken yet.
    pub fn take(&self) -> Option<Vec<u8>> { self.fresh.lock().unwrap().take() }
}
const VIDEO: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
unsafe fn reader(path: &str) -> windows::core::Result<(IMFSourceReader, u32, u32, i32)> {
    let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    MFStartup(MF_VERSION, MFSTARTUP_FULL)?;
    let mut a = None;
    MFCreateAttributes(&mut a, 1)?;
    let a = a.unwrap();
    a.SetUINT32(&MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING, 1)?;
    let path = std::path::absolute(path).map_or(path.to_string(), |p| p.to_string_lossy().into_owned());
    let r = MFCreateSourceReaderFromURL(&HSTRING::from(path), &a)?;
    r.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false)?;
    r.SetStreamSelection(VIDEO, true)?;
    let t = MFCreateMediaType()?;
    t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
    t.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
    r.SetCurrentMediaType(VIDEO, None, &t)?;
    let t = r.GetCurrentMediaType(VIDEO)?;
    let size = t.GetUINT64(&MF_MT_FRAME_SIZE)?;
    let (w, h) = ((size >> 32) as u32, size as u32);
    Ok((r, w, h, t.GetUINT32(&MF_MT_DEFAULT_STRIDE).map_or(w as i32 * 4, |v| v as i32)))
}
