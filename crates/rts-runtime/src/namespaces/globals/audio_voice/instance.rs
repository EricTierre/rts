//! Voice — instance methods. Wrappers das funcoes em `namespaces::audio::engine`.
//! Handle = voice id u64.

use crate::namespaces::audio::engine::{
    engine, stop_voice, voice_field_f32, voice_playing as eng_voice_playing, voice_set_field,
};

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_VOICE_STOP(id: u64, fade_ms: i64) {
    stop_voice(id, fade_ms.max(0) as u32);
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_VOICE_PLAYING(id: u64) -> i64 {
    if eng_voice_playing(id) { 1 } else { 0 }
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_VOICE_ELAPSED_MS(id: u64) -> i64 {
    let Some(eng) = engine() else { return 0 };
    let frames = voice_field_f32(id, |v| v.elapsed_frames as f32);
    (frames * 1000.0 / eng.sample_rate) as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_VOICE_GET_FREQ(id: u64) -> f64 {
    voice_field_f32(id, |v| v.freq) as f64
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_VOICE_SET_FREQ(id: u64, hz: f64) {
    voice_set_field(id, |v| v.freq = hz as f32);
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_VOICE_GET_VOLUME(id: u64) -> f64 {
    voice_field_f32(id, |v| v.volume) as f64
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_VOICE_SET_VOLUME(id: u64, v: f64) {
    voice_set_field(id, |voice| voice.volume = v as f32);
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_VOICE_GET_PAN(id: u64) -> f64 {
    voice_field_f32(id, |v| v.pan) as f64
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_VOICE_SET_PAN(id: u64, p: f64) {
    voice_set_field(id, |v| v.pan = p as f32);
}
