//! Oscillator global class — fabrica de vozes.
//!
//! ```ts
//! const osc = new Oscillator(0, 1200);  // sine 1200Hz
//! osc.setVolume(0.5);
//! osc.setEnvelope(5, 50, 0.7, 200);
//! const voice = osc.start(1000);  // toca por 1s, retorna Voice
//! voice.setFreq(800);
//! voice.stop(50);
//! ```
//!
//! Oscillator armazena config em mapa global indexado por id (u64).
//! Aridade do construtor escolhe presets: 0 args = sine 440Hz default,
//! 2 args = (type, freq).

pub mod abi;
pub mod instance;
