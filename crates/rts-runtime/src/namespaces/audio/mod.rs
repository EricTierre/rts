//! `audio` namespace — POC sintese de tom via cpal.
//!
//! Fase 1 (atual): `audio.tone(freq, ms)` bloqueante. Abre stream
//! de saida, gera sine wave por `ms` milissegundos, fecha. Util pra
//! validar latencia real e arquitetura cpal-no-extern-C.
//!
//! Futuro: stream persistente + multi-tom + captura.

pub mod abi;
pub mod ops;
