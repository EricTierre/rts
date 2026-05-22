//! `audio` namespace — funcoes extern "C" expostas no ABI.
//!
//! - `tone` / `play_tone`: compat com a fase 0 (sine wave bloqueante/async).
//!   Implementadas em cima do engine multi-voz com uma voz unica.
//! - `tone_all_devices`: debug, itera por todos os outputs.
//! - `init` / `close`: lifecycle explicito (opcional).
//! - `master_volume`: gain global.
//! - `_create_oscillator_voice` / `_voice_set_*` / etc: helpers usados
//!   pelas classes JS (Oscillator, Voice, Mixer). Prefixados com `_`
//!   pra deixar claro que sao ABI interno.

use std::thread::sleep;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream, StreamConfig};

use super::engine::{
    create_mixer, engine, mixer_set_field, mixer_stop_all, mixer_voice_count, play_sample_voice,
    play_voice, set_master_volume, stop_voice, voice_field_f32, voice_playing, voice_set_field,
};
use super::sample;
use super::voice::{Envelope, OscType};

fn str_from_abi<'a>(ptr: *const u8, len: i64) -> Option<&'a str> {
    if ptr.is_null() || len < 0 {
        return None;
    }
    let slice = unsafe { std::slice::from_raw_parts(ptr, len as usize) };
    std::str::from_utf8(slice).ok()
}

// ===========================================================================
// COMPAT: tone / play_tone / tone_all_devices
// ===========================================================================

/// Sine wave bloqueante. Equivalente a `play_tone` + `sleep`.
#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_TONE(freq: f64, ms: i64) {
    if ms <= 0 {
        return;
    }
    let env = Envelope {
        attack_ms: 1,
        decay_ms: 0,
        sustain: 1.0,
        release_ms: 5,
    };
    play_voice(
        OscType::Sine,
        freq as f32,
        0.8,
        0.0,
        env,
        Some(ms as u32),
        0,
    );
    sleep(Duration::from_millis((ms + 10) as u64));
}

/// Sine wave fire-and-forget.
#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_PLAY_TONE(freq: f64, ms: i64) {
    if ms <= 0 {
        return;
    }
    let env = Envelope {
        attack_ms: 1,
        decay_ms: 0,
        sustain: 1.0,
        release_ms: 5,
    };
    play_voice(
        OscType::Sine,
        freq as f32,
        0.8,
        0.0,
        env,
        Some(ms as u32),
        0,
    );
}

/// Debug: itera por todos os outputs.
#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_TONE_ALL_DEVICES(freq: f64, ms: i64) {
    if ms <= 0 {
        return;
    }
    let host = cpal::default_host();
    let devices = match host.output_devices() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("[audio] output_devices err: {e}");
            return;
        }
    };
    for (i, dev) in devices.enumerate() {
        let name = dev.name().unwrap_or_else(|_| "?".into());
        eprintln!("[audio] >>> [{i}] testando: {name}");
        match play_on_device(&dev, freq, ms) {
            Ok(()) => eprintln!("[audio]     OK"),
            Err(e) => eprintln!("[audio]     FAIL: {e}"),
        }
        sleep(Duration::from_millis(300));
    }
    eprintln!("[audio] varredura concluida");
}

fn play_on_device(device: &cpal::Device, freq: f64, ms: i64) -> Result<(), String> {
    let config = device
        .default_output_config()
        .map_err(|e| format!("default_output_config: {e}"))?;
    let sample_rate = config.sample_rate().0 as f32;
    let channels = config.channels() as usize;
    let sample_format = config.sample_format();
    let stream_config: StreamConfig = config.into();
    let f = freq as f32;
    let mut phase: f32 = 0.0;
    let stream: Stream = match sample_format {
        SampleFormat::F32 => device.build_output_stream(
            &stream_config,
            move |data: &mut [f32], _| {
                fill_sine(data, channels, sample_rate, f, &mut phase);
            },
            |err| eprintln!("[audio] stream error: {err}"),
            None,
        ),
        other => return Err(format!("sample format nao suportado: {other:?}")),
    }
    .map_err(|e| format!("build_output_stream: {e}"))?;
    stream.play().map_err(|e| format!("play: {e}"))?;
    sleep(Duration::from_millis(ms as u64));
    Ok(())
}

fn fill_sine(data: &mut [f32], channels: usize, sr: f32, freq: f32, phase: &mut f32) {
    let step = freq * std::f32::consts::TAU / sr;
    for frame in data.chunks_mut(channels) {
        let v = phase.sin() * 0.8;
        for s in frame.iter_mut() {
            *s = v;
        }
        *phase += step;
        if *phase > std::f32::consts::TAU {
            *phase -= std::f32::consts::TAU;
        }
    }
}

// ===========================================================================
// LIFECYCLE
// ===========================================================================

/// Forca init do engine. Util pra pre-aquecer antes do hot path.
#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_INIT() {
    let _ = engine();
}

/// No-op por enquanto (engine vive enquanto o processo viver).
#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_CLOSE() {}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_MASTER_VOLUME(v: f64) {
    set_master_volume(v as f32);
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_SAMPLE_RATE() -> f64 {
    engine().map(|e| e.sample_rate as f64).unwrap_or(0.0)
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_CURRENT_TIME_MS() -> i64 {
    let Some(e) = engine() else {
        return 0;
    };
    let frames = e.current_time_frames.load(std::sync::atomic::Ordering::Relaxed);
    (frames as f64 * 1000.0 / e.sample_rate as f64) as i64
}

// ===========================================================================
// VOICE HELPERS (usados pelas classes JS)
// ===========================================================================

/// Cria uma voz e retorna o handle. Args na ABI plana: osc_type como i64
/// (0=sine, 1=square, 2=saw, 3=tri, 4=noise), freq/vol/pan f64,
/// env_a/d/r em ms i64, sustain f64, duration_ms i64 (<0 = infinito),
/// mixer_id u64.
///
/// Aridade 9 - dividido em 2 calls pra simplificar.
#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_PLAY_VOICE(
    osc_kind: i64,
    freq: f64,
    volume: f64,
    pan: f64,
    attack_ms: i64,
    decay_ms: i64,
    sustain: f64,
    release_ms: i64,
    duration_ms: i64,
    mixer_id: u64,
) -> u64 {
    let osc = match osc_kind {
        0 => OscType::Sine,
        1 => OscType::Square,
        2 => OscType::Sawtooth,
        3 => OscType::Triangle,
        4 => OscType::Noise,
        _ => OscType::Sine,
    };
    let env = Envelope {
        attack_ms: attack_ms.max(0) as u32,
        decay_ms: decay_ms.max(0) as u32,
        sustain: sustain as f32,
        release_ms: release_ms.max(0) as u32,
    };
    let dur = if duration_ms < 0 {
        None
    } else {
        Some(duration_ms as u32)
    };
    play_voice(osc, freq as f32, volume as f32, pan as f32, env, dur, mixer_id).unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_VOICE_STOP(id: u64, fade_ms: i64) {
    stop_voice(id, fade_ms.max(0) as u32);
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_VOICE_PLAYING(id: u64) -> i64 {
    if voice_playing(id) { 1 } else { 0 }
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_VOICE_GET_FREQ(id: u64) -> f64 {
    voice_field_f32(id, |v| v.freq) as f64
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_VOICE_SET_FREQ(id: u64, freq: f64) {
    voice_set_field(id, |v| v.freq = freq as f32);
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_VOICE_GET_VOLUME(id: u64) -> f64 {
    voice_field_f32(id, |v| v.volume) as f64
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_VOICE_SET_VOLUME(id: u64, vol: f64) {
    voice_set_field(id, |v| v.volume = vol as f32);
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_VOICE_GET_PAN(id: u64) -> f64 {
    voice_field_f32(id, |v| v.pan) as f64
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_VOICE_SET_PAN(id: u64, pan: f64) {
    voice_set_field(id, |v| v.pan = pan as f32);
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_VOICE_ELAPSED_MS(id: u64) -> i64 {
    let Some(eng) = engine() else { return 0 };
    let frames = voice_field_f32(id, |v| v.elapsed_frames as f32);
    (frames * 1000.0 / eng.sample_rate) as i64
}

// ===========================================================================
// MIXER HELPERS
// ===========================================================================

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_MIXER_CREATE() -> u64 {
    create_mixer()
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_MIXER_SET_VOLUME(id: u64, vol: f64) {
    mixer_set_field(id, |m| m.volume = vol as f32);
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_MIXER_SET_PAN(id: u64, pan: f64) {
    mixer_set_field(id, |m| m.pan = pan as f32);
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_MIXER_SET_MUTE(id: u64, mute: i64) {
    mixer_set_field(id, |m| m.mute = mute != 0);
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_MIXER_STOP_ALL(id: u64, fade_ms: i64) {
    mixer_stop_all(id, fade_ms.max(0) as u32);
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_MIXER_VOICE_COUNT(id: u64) -> i64 {
    mixer_voice_count(id)
}

// ===========================================================================
// SAMPLE / WAV
// ===========================================================================

/// Carrega WAV do disco. Retorna sample handle (0 em erro).
#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_LOAD_WAV(path_ptr: *const u8, path_len: i64) -> u64 {
    let Some(path) = str_from_abi(path_ptr, path_len) else {
        return 0;
    };
    match sample::load_wav(path) {
        Ok(s) => sample::alloc(s),
        Err(e) => {
            eprintln!("[audio] load_wav('{path}') failed: {e}");
            0
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_SAMPLE_FREE(id: u64) {
    sample::free(id);
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_SAMPLE_DURATION_MS(id: u64) -> i64 {
    sample::get(id).map(|s| s.duration_ms() as i64).unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_SAMPLE_SAMPLE_RATE(id: u64) -> i64 {
    sample::get(id).map(|s| s.sample_rate as i64).unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_SAMPLE_CHANNELS(id: u64) -> i64 {
    sample::get(id).map(|s| s.channels as i64).unwrap_or(0)
}

/// Toca um sample no mixer. Retorna voice id (0 em erro).
#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_PLAY_SAMPLE(
    sample_id: u64,
    volume: f64,
    pan: f64,
    playback_rate: f64,
    looping: i64,
    mixer_id: u64,
) -> u64 {
    play_sample_voice(
        sample_id,
        volume as f32,
        pan as f32,
        playback_rate as f32,
        looping != 0,
        mixer_id,
    )
    .unwrap_or(0)
}
