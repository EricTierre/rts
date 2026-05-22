//! Oscillator — config armazenada em HashMap global indexada por handle.
//! O handle eh um contador atomico — nao usa HandleTable porque a config
//! eh leve e nao precisa de GC scanner.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::namespaces::audio::engine::play_voice;
use crate::namespaces::audio::voice::{Envelope, OscType};

#[derive(Clone, Debug)]
struct OscConfig {
    osc: OscType,
    freq: f32,
    volume: f32,
    pan: f32,
    env: Envelope,
    mixer_id: u64,
}

impl Default for OscConfig {
    fn default() -> Self {
        Self {
            osc: OscType::Sine,
            freq: 440.0,
            volume: 0.5,
            pan: 0.0,
            env: Envelope::default(),
            mixer_id: 0,
        }
    }
}

static OSC_ID: AtomicU64 = AtomicU64::new(1);
static OSC_STORE: OnceLock<Mutex<HashMap<u64, OscConfig>>> = OnceLock::new();

fn store() -> &'static Mutex<HashMap<u64, OscConfig>> {
    OSC_STORE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn osc_kind_from_i64(k: i64) -> OscType {
    match k {
        0 => OscType::Sine,
        1 => OscType::Square,
        2 => OscType::Sawtooth,
        3 => OscType::Triangle,
        4 => OscType::Noise,
        _ => OscType::Sine,
    }
}

fn alloc(cfg: OscConfig) -> u64 {
    let id = OSC_ID.fetch_add(1, Ordering::Relaxed);
    if let Ok(mut s) = store().lock() {
        s.insert(id, cfg);
    }
    id
}

fn with_cfg<F: FnOnce(&mut OscConfig)>(id: u64, f: F) {
    if let Ok(mut s) = store().lock() {
        if let Some(c) = s.get_mut(&id) {
            f(c);
        }
    }
}

fn get_cfg(id: u64) -> Option<OscConfig> {
    store().lock().ok().and_then(|s| s.get(&id).cloned())
}

// ─── Constructors ─────────────────────────────────────────────────────────────

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_OSC_NEW() -> u64 {
    alloc(OscConfig::default())
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_OSC_NEW_TYPE_FREQ(kind: i64, freq: f64) -> u64 {
    let cfg = OscConfig {
        osc: osc_kind_from_i64(kind),
        freq: freq as f32,
        ..Default::default()
    };
    alloc(cfg)
}

// ─── Setters ──────────────────────────────────────────────────────────────────

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_OSC_SET_TYPE(id: u64, kind: i64) {
    with_cfg(id, |c| c.osc = osc_kind_from_i64(kind));
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_OSC_SET_FREQ(id: u64, freq: f64) {
    with_cfg(id, |c| c.freq = freq as f32);
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_OSC_SET_VOLUME(id: u64, v: f64) {
    with_cfg(id, |c| c.volume = v as f32);
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_OSC_SET_PAN(id: u64, p: f64) {
    with_cfg(id, |c| c.pan = p as f32);
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_OSC_SET_ENVELOPE(
    id: u64,
    attack_ms: i64,
    decay_ms: i64,
    sustain: f64,
    release_ms: i64,
) {
    with_cfg(id, |c| {
        c.env.attack_ms = attack_ms.max(0) as u32;
        c.env.decay_ms = decay_ms.max(0) as u32;
        c.env.sustain = sustain as f32;
        c.env.release_ms = release_ms.max(0) as u32;
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_OSC_SET_MIXER(id: u64, mixer_id: u64) {
    with_cfg(id, |c| c.mixer_id = mixer_id);
}

// ─── Action ───────────────────────────────────────────────────────────────────

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_OSC_START(id: u64, ms: i64) -> u64 {
    let Some(cfg) = get_cfg(id) else { return 0 };
    let dur = if ms < 0 { None } else { Some(ms as u32) };
    play_voice(cfg.osc, cfg.freq, cfg.volume, cfg.pan, cfg.env, dur, cfg.mixer_id).unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_GL_OSC_FREE(id: u64) {
    if let Ok(mut s) = store().lock() {
        s.remove(&id);
    }
}
