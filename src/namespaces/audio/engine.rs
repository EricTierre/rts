//! Audio engine — stream cpal global + mixer multi-voz.
//!
//! Concorrencia:
//! - Estado mutavel (Vec<Voice>) vive em Mutex<EngineState>
//! - Callback do cpal pega lock por bloco (~1024 samples, ~22ms @48k).
//!   Contencao baixa porque mutacoes da thread principal sao curtas
//!   (push/swap fields). Se virar gargalo, migrar pra arc-swap +
//!   command queue (SPSC). Por enquanto Mutex eh simples e correto.
//! - VOICE_ID e MIXER_ID sao atomicos globais.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream, StreamConfig};

use super::voice::{Envelope, OscType, Voice};

pub static VOICE_ID: AtomicU64 = AtomicU64::new(1);
pub static MIXER_ID: AtomicU64 = AtomicU64::new(1);

/// Mixer logico (bus). Tem volume/pan proprios; vozes referenciam
/// `mixer_id` e o engine aplica o gain do mixer ao somar.
#[derive(Clone, Debug)]
pub struct MixerState {
    pub id: u64,
    pub volume: f32,
    pub pan: f32,
    pub mute: bool,
}

impl MixerState {
    pub fn new(id: u64) -> Self {
        Self {
            id,
            volume: 1.0,
            pan: 0.0,
            mute: false,
        }
    }
}

pub struct EngineState {
    pub voices: Vec<Voice>,
    pub mixers: Vec<MixerState>,
    pub master_volume: f32,
}

impl EngineState {
    fn new() -> Self {
        // mixer 0 = master/default
        Self {
            voices: Vec::with_capacity(64),
            mixers: vec![MixerState::new(0)],
            master_volume: 1.0,
        }
    }

    pub fn mixer_mut(&mut self, id: u64) -> Option<&mut MixerState> {
        self.mixers.iter_mut().find(|m| m.id == id)
    }

    pub fn mixer(&self, id: u64) -> Option<&MixerState> {
        self.mixers.iter().find(|m| m.id == id)
    }

    pub fn voice_mut(&mut self, id: u64) -> Option<&mut Voice> {
        self.voices.iter_mut().find(|v| v.id == id)
    }
}

pub struct AudioEngine {
    pub state: Arc<Mutex<EngineState>>,
    pub sample_rate: f32,
    pub channels: usize,
    pub current_time_frames: Arc<AtomicU64>,
    _stream: Stream,
}

unsafe impl Send for AudioEngine {}
unsafe impl Sync for AudioEngine {}

static ENGINE: OnceLock<Option<AudioEngine>> = OnceLock::new();

pub fn engine() -> Option<&'static AudioEngine> {
    ENGINE.get_or_init(init_engine).as_ref()
}

fn init_engine() -> Option<AudioEngine> {
    let host = cpal::default_host();
    let device = host.default_output_device()?;
    let config = device.default_output_config().ok()?;
    let sample_rate = config.sample_rate().0 as f32;
    let channels = config.channels() as usize;
    let sample_format = config.sample_format();
    let stream_config: StreamConfig = config.into();

    let state = Arc::new(Mutex::new(EngineState::new()));
    let state_cb = Arc::clone(&state);
    let current_time = Arc::new(AtomicU64::new(0));
    let current_time_cb = Arc::clone(&current_time);

    let stream: Stream = match sample_format {
        SampleFormat::F32 => device
            .build_output_stream(
                &stream_config,
                move |data: &mut [f32], _| {
                    render_callback_f32(data, channels, sample_rate, &state_cb, &current_time_cb);
                },
                |err| eprintln!("[audio] stream error: {err}"),
                None,
            )
            .ok()?,
        other => {
            eprintln!("[audio] sample format nao suportado: {other:?} (so' F32 por enquanto)");
            return None;
        }
    };
    stream.play().ok()?;

    Some(AudioEngine {
        state,
        sample_rate,
        channels,
        current_time_frames: current_time,
        _stream: stream,
    })
}

fn render_callback_f32(
    data: &mut [f32],
    channels: usize,
    sample_rate: f32,
    state: &Arc<Mutex<EngineState>>,
    current_time: &Arc<AtomicU64>,
) {
    // zera buffer primeiro
    for s in data.iter_mut() {
        *s = 0.0;
    }
    let mut st = match state.try_lock() {
        Ok(s) => s,
        Err(_) => return, // tudo bem - bloco vira silencio
    };
    let master = st.master_volume;

    // pre-pega mixers como copia local pra evitar empredtimo duplo
    let mixers: Vec<MixerState> = st.mixers.clone();

    let mut frame_count: u64 = 0;
    for frame in data.chunks_mut(channels) {
        let mut left = 0.0_f32;
        let mut right = 0.0_f32;
        for v in st.voices.iter_mut() {
            if v.finished {
                continue;
            }
            let m = mixers.iter().find(|m| m.id == v.mixer_id);
            let (mvol, mpan, mute) = match m {
                Some(m) => (m.volume, m.pan, m.mute),
                None => (1.0, 0.0, false),
            };
            if mute {
                let _ = v.next_sample(sample_rate); // continua avancando o tempo
                continue;
            }
            let s = v.next_sample(sample_rate) * mvol;
            // pan: -1=esq, 0=centro, 1=dir. Combina voice.pan + mixer.pan.
            let pan = (v.pan + mpan).clamp(-1.0, 1.0);
            let l_gain = ((1.0 - pan) * 0.5).sqrt();
            let r_gain = ((1.0 + pan) * 0.5).sqrt();
            left += s * l_gain;
            right += s * r_gain;
        }
        // master + clamp
        left = (left * master).clamp(-1.0, 1.0);
        right = (right * master).clamp(-1.0, 1.0);

        match channels {
            1 => frame[0] = (left + right) * 0.5,
            2 => {
                frame[0] = left;
                frame[1] = right;
            }
            n if n >= 2 => {
                frame[0] = left;
                frame[1] = right;
                for s in &mut frame[2..] {
                    *s = 0.0;
                }
            }
            _ => {}
        }
        frame_count += 1;
    }

    // GC: remove vozes finalizadas
    st.voices.retain(|v| !v.finished);
    current_time.fetch_add(frame_count, Ordering::Relaxed);
}

// API pra ops/classes acessarem o engine de forma estavel.

pub fn next_voice_id() -> u64 {
    VOICE_ID.fetch_add(1, Ordering::Relaxed)
}

pub fn next_mixer_id() -> u64 {
    MIXER_ID.fetch_add(1, Ordering::Relaxed)
}

pub fn play_sample_voice(
    sample_id: u64,
    volume: f32,
    pan: f32,
    playback_rate: f32,
    looping: bool,
    mixer_id: u64,
) -> Option<u64> {
    let sample = super::sample::get(sample_id)?;
    let eng = engine()?;
    let id = next_voice_id();
    let mut v = super::voice::Voice::new_sample(
        id,
        sample.data.clone(),
        sample.sample_rate,
        sample.channels,
        mixer_id,
    );
    v.volume = volume;
    v.pan = pan;
    v.playback_rate = playback_rate;
    v.looping = looping;
    // envelope simples pra evitar click no inicio
    v.env = Envelope {
        attack_ms: 2,
        decay_ms: 0,
        sustain: 1.0,
        release_ms: 20,
    };
    let mut st = eng.state.lock().ok()?;
    st.voices.push(v);
    Some(id)
}

pub fn play_voice(
    osc: OscType,
    freq: f32,
    volume: f32,
    pan: f32,
    env: Envelope,
    duration_ms: Option<u32>,
    mixer_id: u64,
) -> Option<u64> {
    let eng = engine()?;
    let id = next_voice_id();
    let mut v = Voice::new(id, osc, freq, mixer_id);
    v.volume = volume;
    v.pan = pan;
    v.env = env;
    v.duration_ms = duration_ms;
    let mut st = eng.state.lock().ok()?;
    st.voices.push(v);
    Some(id)
}

pub fn stop_voice(id: u64, fade_ms: u32) {
    let Some(eng) = engine() else {
        return;
    };
    let Ok(mut st) = eng.state.lock() else {
        return;
    };
    if let Some(v) = st.voice_mut(id) {
        v.release_fade(fade_ms);
    }
}

pub fn voice_field_f32(id: u64, get: impl Fn(&Voice) -> f32) -> f32 {
    let Some(eng) = engine() else {
        return 0.0;
    };
    let Ok(st) = eng.state.lock() else {
        return 0.0;
    };
    st.voices.iter().find(|v| v.id == id).map(get).unwrap_or(0.0)
}

pub fn voice_set_field(id: u64, set: impl FnOnce(&mut Voice)) {
    let Some(eng) = engine() else {
        return;
    };
    let Ok(mut st) = eng.state.lock() else {
        return;
    };
    if let Some(v) = st.voice_mut(id) {
        set(v);
    }
}

pub fn voice_playing(id: u64) -> bool {
    let Some(eng) = engine() else {
        return false;
    };
    let Ok(st) = eng.state.lock() else {
        return false;
    };
    st.voices.iter().any(|v| v.id == id && !v.finished)
}

pub fn create_mixer() -> u64 {
    let Some(eng) = engine() else {
        return 0;
    };
    let id = next_mixer_id();
    if let Ok(mut st) = eng.state.lock() {
        st.mixers.push(MixerState::new(id));
    }
    id
}

pub fn mixer_set_field(id: u64, set: impl FnOnce(&mut MixerState)) {
    let Some(eng) = engine() else {
        return;
    };
    let Ok(mut st) = eng.state.lock() else {
        return;
    };
    if let Some(m) = st.mixer_mut(id) {
        set(m);
    }
}

pub fn mixer_voice_count(id: u64) -> i64 {
    let Some(eng) = engine() else {
        return 0;
    };
    let Ok(st) = eng.state.lock() else {
        return 0;
    };
    st.voices.iter().filter(|v| v.mixer_id == id && !v.finished).count() as i64
}

pub fn mixer_stop_all(id: u64, fade_ms: u32) {
    let Some(eng) = engine() else {
        return;
    };
    let Ok(mut st) = eng.state.lock() else {
        return;
    };
    for v in st.voices.iter_mut() {
        if v.mixer_id == id {
            v.release_fade(fade_ms);
        }
    }
}

pub fn set_master_volume(v: f32) {
    let Some(eng) = engine() else {
        return;
    };
    let Ok(mut st) = eng.state.lock() else {
        return;
    };
    st.master_volume = v.clamp(0.0, 2.0);
}
