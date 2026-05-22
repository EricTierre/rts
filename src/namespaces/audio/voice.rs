//! Voice — uma "nota" tocando no mixer.
//!
//! Cada voz tem: forma de onda (oscilador), envelope ADSR, volume, pan,
//! frequencia, fase acumulada, idade em frames.

use std::f32::consts::TAU;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OscType {
    Sine,
    Square,
    Sawtooth,
    Triangle,
    Noise,
}

impl OscType {
    pub fn from_str_lc(s: &str) -> Option<Self> {
        match s {
            "sine" => Some(Self::Sine),
            "square" => Some(Self::Square),
            "sawtooth" | "saw" => Some(Self::Sawtooth),
            "triangle" | "tri" => Some(Self::Triangle),
            "noise" => Some(Self::Noise),
            _ => None,
        }
    }
}

/// Envelope ADSR em ms. attack/decay/release sao duracoes; sustain eh
/// nivel (0..1) durante o hold.
#[derive(Clone, Copy, Debug)]
pub struct Envelope {
    pub attack_ms: u32,
    pub decay_ms: u32,
    pub sustain: f32,
    pub release_ms: u32,
}

impl Default for Envelope {
    fn default() -> Self {
        Self {
            attack_ms: 1,
            decay_ms: 0,
            sustain: 1.0,
            release_ms: 5,
        }
    }
}

/// Estado dinamico de uma voz processada pelo mixer.
#[derive(Clone)]
pub struct Voice {
    pub id: u64,
    pub osc: OscType,
    pub freq: f32,
    pub volume: f32,
    pub pan: f32,
    pub env: Envelope,
    pub duration_ms: Option<u32>,
    pub mixer_id: u64,

    // estado interno (mutavel no callback)
    pub phase: f32,
    pub elapsed_frames: u64,
    pub release_started_frame: Option<u64>,
    pub finished: bool,

    // xorshift state pra noise
    pub rng: u32,

    // Sample playback (None = oscillator only).
    // `sample_data` interleaved f32 (channels*frames).
    // `sample_pos` em frames f32 (frac pra pitch shift).
    pub sample_data: Option<Arc<Vec<f32>>>,
    pub sample_channels: u16,
    pub sample_rate_hz: u32,
    pub sample_pos: f32,
    pub playback_rate: f32, // 1.0 = pitch original
    pub looping: bool,
}

impl Voice {
    pub fn new(id: u64, osc: OscType, freq: f32, mixer_id: u64) -> Self {
        Self {
            id,
            osc,
            freq,
            volume: 1.0,
            pan: 0.0,
            env: Envelope::default(),
            duration_ms: None,
            mixer_id,
            phase: 0.0,
            elapsed_frames: 0,
            release_started_frame: None,
            finished: false,
            rng: (id as u32).wrapping_mul(2654435761).wrapping_add(1),
            sample_data: None,
            sample_channels: 0,
            sample_rate_hz: 0,
            sample_pos: 0.0,
            playback_rate: 1.0,
            looping: false,
        }
    }

    /// Cria uma voz pra tocar um sample PCM (substitui oscilador).
    pub fn new_sample(
        id: u64,
        data: Arc<Vec<f32>>,
        sample_rate_hz: u32,
        channels: u16,
        mixer_id: u64,
    ) -> Self {
        let mut v = Self::new(id, OscType::Sine, 0.0, mixer_id);
        v.sample_data = Some(data);
        v.sample_rate_hz = sample_rate_hz;
        v.sample_channels = channels;
        v.playback_rate = 1.0;
        v
    }

    /// Calcula o gain do envelope no frame atual.
    /// `sr` = sample rate em Hz.
    fn envelope_gain(&self, sr: f32) -> f32 {
        let frame = self.elapsed_frames as f32;
        let attack_frames = self.env.attack_ms as f32 * sr / 1000.0;
        let decay_frames = self.env.decay_ms as f32 * sr / 1000.0;
        let release_frames = self.env.release_ms as f32 * sr / 1000.0;

        if let Some(start) = self.release_started_frame {
            let rf = (frame - start as f32).max(0.0);
            if release_frames <= 0.0 {
                return 0.0;
            }
            let t = rf / release_frames;
            if t >= 1.0 {
                return 0.0;
            }
            // sustain level decaindo pra 0
            return self.env.sustain * (1.0 - t);
        }

        if frame < attack_frames {
            if attack_frames <= 0.0 {
                return 1.0;
            }
            return frame / attack_frames;
        }
        let after_attack = frame - attack_frames;
        if after_attack < decay_frames {
            if decay_frames <= 0.0 {
                return self.env.sustain;
            }
            let t = after_attack / decay_frames;
            return 1.0 + (self.env.sustain - 1.0) * t;
        }
        self.env.sustain
    }

    /// Gera o proximo sample (mono, antes de pan). Avanca phase e elapsed.
    pub fn next_sample(&mut self, sr: f32) -> f32 {
        if self.finished {
            return 0.0;
        }
        // duracao definida -> dispara release no fim
        if let Some(dur_ms) = self.duration_ms {
            let dur_frames = dur_ms as u64 * sr as u64 / 1000;
            if self.release_started_frame.is_none() && self.elapsed_frames >= dur_frames {
                self.release_started_frame = Some(self.elapsed_frames);
            }
        }

        // === Sample playback path ===
        if let Some(data) = &self.sample_data {
            let env_gain = self.envelope_gain(sr);
            let channels = self.sample_channels.max(1) as usize;
            let total_frames = data.len() / channels;
            let pos = self.sample_pos as usize;
            let raw = if pos >= total_frames {
                if self.looping {
                    self.sample_pos = 0.0;
                    let frame_idx = 0 * channels;
                    let mut sum = 0.0;
                    for c in 0..channels {
                        sum += data[frame_idx + c];
                    }
                    sum / channels as f32
                } else {
                    self.finished = true;
                    return 0.0;
                }
            } else {
                let frame_idx = pos * channels;
                let mut sum = 0.0;
                for c in 0..channels {
                    sum += data[frame_idx + c];
                }
                sum / channels as f32
            };
            // avanca pos pelo playback_rate ajustado pela diferenca de sample rate
            let rate_adj = (self.sample_rate_hz as f32 / sr) * self.playback_rate;
            self.sample_pos += rate_adj;
            self.elapsed_frames += 1;
            // detecta fim release
            if let Some(start) = self.release_started_frame {
                let release_frames = self.env.release_ms as u64 * sr as u64 / 1000;
                if self.elapsed_frames >= start + release_frames {
                    self.finished = true;
                }
            }
            return raw * env_gain * self.volume;
        }

        // === Oscillator path ===
        let raw = match self.osc {
            OscType::Sine => self.phase.sin(),
            OscType::Square => {
                if self.phase.sin() >= 0.0 {
                    1.0
                } else {
                    -1.0
                }
            }
            OscType::Sawtooth => {
                let t = (self.phase / TAU).fract();
                2.0 * t - 1.0
            }
            OscType::Triangle => {
                let t = (self.phase / TAU).fract();
                if t < 0.5 {
                    4.0 * t - 1.0
                } else {
                    3.0 - 4.0 * t
                }
            }
            OscType::Noise => {
                // xorshift32
                let mut x = self.rng;
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                self.rng = x;
                (x as f32 / u32::MAX as f32) * 2.0 - 1.0
            }
        };

        let env_gain = self.envelope_gain(sr);

        // avanca phase
        let step = self.freq * TAU / sr;
        self.phase += step;
        if self.phase > TAU {
            self.phase -= TAU;
        }
        self.elapsed_frames += 1;

        // detecta fim do release
        if let Some(start) = self.release_started_frame {
            let release_frames = self.env.release_ms as u64 * sr as u64 / 1000;
            if self.elapsed_frames >= start + release_frames {
                self.finished = true;
            }
        }

        raw * env_gain * self.volume
    }

    /// Dispara a fase de release.
    pub fn release(&mut self) {
        if self.release_started_frame.is_none() {
            self.release_started_frame = Some(self.elapsed_frames);
        }
    }

    /// Dispara release com fade custom (sobrescreve env.release_ms).
    pub fn release_fade(&mut self, fade_ms: u32) {
        self.env.release_ms = fade_ms;
        self.release();
    }

    pub fn elapsed_ms(&self, sr: f32) -> u64 {
        (self.elapsed_frames as f32 * 1000.0 / sr) as u64
    }
}
