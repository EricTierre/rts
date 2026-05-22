//! AudioSample — PCM em memoria + WAV loader.
//!
//! Samples sao armazenados em mapa global indexado por handle (similar ao
//! Oscillator). Cada AudioSample tem buffer Vec<f32> interleaved (channels),
//! sample_rate, channels.
//!
//! Player de sample (SamplePlayback) eh uma voz especial no mixer: em vez
//! de gerar via oscillator, le do buffer com pitch (playback_rate).

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Clone)]
pub struct AudioSample {
    /// PCM f32 interleaved (frame0_ch0, frame0_ch1, frame1_ch0, ...).
    pub data: Arc<Vec<f32>>,
    pub sample_rate: u32,
    pub channels: u16,
}

impl AudioSample {
    pub fn duration_ms(&self) -> u64 {
        let frames = self.data.len() / self.channels.max(1) as usize;
        (frames as u64 * 1000) / self.sample_rate.max(1) as u64
    }
}

static SAMPLE_ID: AtomicU64 = AtomicU64::new(1);
static SAMPLES: OnceLock<Mutex<HashMap<u64, AudioSample>>> = OnceLock::new();

fn store() -> &'static Mutex<HashMap<u64, AudioSample>> {
    SAMPLES.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn alloc(s: AudioSample) -> u64 {
    let id = SAMPLE_ID.fetch_add(1, Ordering::Relaxed);
    if let Ok(mut m) = store().lock() {
        m.insert(id, s);
    }
    id
}

pub fn get(id: u64) -> Option<AudioSample> {
    store().lock().ok().and_then(|m| m.get(&id).cloned())
}

pub fn free(id: u64) {
    if let Ok(mut m) = store().lock() {
        m.remove(&id);
    }
}

/// Carrega WAV via crate `hound`. Converte automaticamente para f32
/// interleaved. Suporta PCM int (8/16/24/32) e IEEE float.
pub fn load_wav(path: &str) -> Result<AudioSample, String> {
    let mut reader = hound::WavReader::open(Path::new(path))
        .map_err(|e| format!("open {path}: {e}"))?;
    let spec = reader.spec();
    let channels = spec.channels;
    let sample_rate = spec.sample_rate;

    let data: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => reader
            .samples::<f32>()
            .filter_map(|s| s.ok())
            .collect(),
        hound::SampleFormat::Int => {
            let bits = spec.bits_per_sample;
            let scale = (1i64 << (bits - 1)) as f32;
            reader
                .samples::<i32>()
                .filter_map(|s| s.ok())
                .map(|s| (s as f32) / scale)
                .collect()
        }
    };

    Ok(AudioSample {
        data: Arc::new(data),
        sample_rate,
        channels,
    })
}
