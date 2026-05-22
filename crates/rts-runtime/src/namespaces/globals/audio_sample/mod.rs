//! AudioSample global class — PCM sample carregado de WAV.
//!
//! ```ts
//! const kick = AudioSample.load("./kick.wav");
//! console.log(kick.durationMs);  // 500
//! kick.play(0.8, 0.0, 1.0, false);  // volume, pan, rate, loop
//! ```

pub mod abi;
pub mod instance;
