//! AudioSample — static + instance methods.
//! Handle eh um sample id no store global.

use crate::namespaces::audio::engine::play_sample_voice;
use crate::namespaces::audio::sample::{self, load_wav};

fn str_from(ptr: *const u8, len: i64) -> Option<&'static str> {
    if ptr.is_null() || len < 0 {
        return None;
    }
    let slice = unsafe { std::slice::from_raw_parts(ptr, len as usize) };
    std::str::from_utf8(slice).ok()
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_SAMPLE_LOAD(path_ptr: *const u8, path_len: i64) -> u64 {
    let Some(path) = str_from(path_ptr, path_len) else {
        return 0;
    };
    match load_wav(path) {
        Ok(s) => sample::alloc(s),
        Err(e) => {
            eprintln!("[audio] AudioSample.load('{path}'): {e}");
            0
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_SAMPLE_PLAY(
    id: u64,
    volume: f64,
    pan: f64,
    rate: f64,
    looping: i64,
) -> u64 {
    play_sample_voice(id, volume as f32, pan as f32, rate as f32, looping != 0, 0).unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_SAMPLE_PLAY_ON(
    id: u64,
    mixer_id: u64,
    volume: f64,
    pan: f64,
    rate: f64,
    looping: i64,
) -> u64 {
    play_sample_voice(
        id,
        volume as f32,
        pan as f32,
        rate as f32,
        looping != 0,
        mixer_id,
    )
    .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_SAMPLE_DURATION(id: u64) -> i64 {
    sample::get(id).map(|s| s.duration_ms() as i64).unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_SAMPLE_RATE(id: u64) -> i64 {
    sample::get(id).map(|s| s.sample_rate as i64).unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_SAMPLE_CHANNELS(id: u64) -> i64 {
    sample::get(id).map(|s| s.channels as i64).unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_SAMPLE_FREE(id: u64) {
    sample::free(id);
}
