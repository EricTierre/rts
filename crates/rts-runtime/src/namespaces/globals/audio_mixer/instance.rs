//! Mixer — constructor + methods. Wrappers de namespaces::audio::engine.

use crate::namespaces::audio::engine::{
    create_mixer, mixer_set_field, mixer_stop_all, mixer_voice_count,
};

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_MIXER_NEW() -> u64 {
    create_mixer()
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_MIXER_SET_VOLUME(id: u64, v: f64) {
    mixer_set_field(id, |m| m.volume = v as f32);
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_MIXER_SET_PAN(id: u64, p: f64) {
    mixer_set_field(id, |m| m.pan = p as f32);
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_MIXER_SET_MUTE(id: u64, mute: i64) {
    mixer_set_field(id, |m| m.mute = mute != 0);
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_MIXER_STOP_ALL(id: u64, fade_ms: i64) {
    mixer_stop_all(id, fade_ms.max(0) as u32);
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_MIXER_VOICE_COUNT(id: u64) -> i64 {
    mixer_voice_count(id)
}
