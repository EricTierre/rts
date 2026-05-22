//! `audio` namespace — sistema de audio do RTS.
//!
//! Arquitetura:
//! - `engine`: stream cpal global + mixer multi-voz lock-free (arc-swap)
//! - `voice`: estrutura de uma voz tocando (osc + envelope + state)
//! - `ops`: funcoes `extern "C"` expostas pelo namespace
//!
//! API publica:
//! - `audio.tone(freq, ms)` bloqueante (compat)
//! - `audio.play_tone(freq, ms)` fire-and-forget
//! - `audio.tone_all_devices(freq, ms)` debug
//! - `audio.init()` / `audio.close()` (lifecycle explicito, opcional)
//! - `audio.master_volume(v)` global 0..1
//!
//! Classes JS (em globals/oscillator/, globals/voice/, globals/mixer/)
//! batem nas primitivas daqui.

pub mod abi;
pub mod engine;
pub mod ops;
pub mod sample;
pub mod voice;
