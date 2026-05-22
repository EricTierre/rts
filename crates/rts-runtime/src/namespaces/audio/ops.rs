//! `audio` namespace — implementacao cpal.
//!
//! Estrategia: lazy-init de um stream de saida cacheado em
//! thread_local. Cada `tone(freq, ms)` muda a frequencia compartilhada
//! via Arc<Mutex<f32>>, espera `ms`, depois zera a frequencia (silencio).
//! Mantemos o stream aberto pra evitar o overhead de re-open (~50ms).

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::{sleep, spawn};
use std::time::Duration;

static TONE_EPOCH: AtomicU64 = AtomicU64::new(0);

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Sample, SampleFormat, Stream, StreamConfig};

struct AudioCtx {
    freq: Arc<Mutex<f32>>,
    sample_rate: f32,
    // Stream mantido vivo enquanto o ctx existir. Nao usamos sleep+drop;
    // sleep mantem o stream tocando, depois zeramos a freq.
    _stream: Stream,
}

unsafe impl Send for AudioCtx {}
unsafe impl Sync for AudioCtx {}

static AUDIO: OnceLock<Option<AudioCtx>> = OnceLock::new();

fn init() -> Option<&'static AudioCtx> {
    AUDIO
        .get_or_init(|| {
            let host = cpal::default_host();
            eprintln!("[audio] host: {:?}", host.id());
            if let Ok(devices) = host.output_devices() {
                eprintln!("[audio] outputs disponiveis:");
                for (i, d) in devices.enumerate() {
                    eprintln!("  [{i}] {:?}", d.name().ok());
                }
            }
            let device = match host.default_output_device() {
                Some(d) => d,
                None => {
                    eprintln!("[audio] no default output device");
                    return None;
                }
            };
            eprintln!("[audio] device: {:?}", device.name().ok());
            let config = match device.default_output_config() {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("[audio] default_output_config err: {e}");
                    return None;
                }
            };
            let sample_rate = config.sample_rate().0 as f32;
            let channels = config.channels() as usize;
            let sample_format = config.sample_format();
            eprintln!(
                "[audio] sr={sample_rate} ch={channels} fmt={sample_format:?}"
            );
            let stream_config: StreamConfig = config.into();

            let freq = Arc::new(Mutex::new(0.0_f32));
            let freq_cb = Arc::clone(&freq);
            let mut phase: f32 = 0.0;

            let stream_res: Result<Stream, cpal::BuildStreamError> = match sample_format {
                SampleFormat::F32 => device.build_output_stream(
                    &stream_config,
                    move |data: &mut [f32], _| {
                        let f = *freq_cb.lock().unwrap();
                        fill_sine_f32(data, channels, sample_rate, f, &mut phase);
                    },
                    |err| eprintln!("[audio] stream error: {err}"),
                    None,
                ),
                SampleFormat::I16 => device.build_output_stream(
                    &stream_config,
                    move |data: &mut [i16], _| {
                        let f = *freq_cb.lock().unwrap();
                        fill_sine_int(data, channels, sample_rate, f, &mut phase);
                    },
                    |err| eprintln!("[audio] stream error: {err}"),
                    None,
                ),
                SampleFormat::U16 => device.build_output_stream(
                    &stream_config,
                    move |data: &mut [u16], _| {
                        let f = *freq_cb.lock().unwrap();
                        fill_sine_int(data, channels, sample_rate, f, &mut phase);
                    },
                    |err| eprintln!("[audio] stream error: {err}"),
                    None,
                ),
                other => {
                    eprintln!("[audio] sample format nao suportado: {other:?}");
                    return None;
                }
            };
            let stream = match stream_res {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("[audio] build_output_stream err: {e}");
                    return None;
                }
            };
            if let Err(e) = stream.play() {
                eprintln!("[audio] stream.play err: {e}");
                return None;
            }
            eprintln!("[audio] stream playing");
            Some(AudioCtx {
                freq,
                sample_rate,
                _stream: stream,
            })
        })
        .as_ref()
}

fn fill_sine_f32(
    data: &mut [f32],
    channels: usize,
    sample_rate: f32,
    freq: f32,
    phase: &mut f32,
) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static LOGGED: AtomicBool = AtomicBool::new(false);
    if !LOGGED.swap(true, Ordering::Relaxed) {
        eprintln!(
            "[audio] primeiro callback F32: data.len()={} channels={} sr={} freq={}",
            data.len(),
            channels,
            sample_rate,
            freq
        );
    }
    if freq <= 0.0 {
        for s in data.iter_mut() {
            *s = 0.0;
        }
        return;
    }
    let step = freq * 2.0 * std::f32::consts::PI / sample_rate;
    let amp: f32 = 0.8;
    for frame in data.chunks_mut(channels) {
        let v = phase.sin() * amp;
        for s in frame.iter_mut() {
            *s = v;
        }
        *phase += step;
        if *phase > 2.0 * std::f32::consts::PI {
            *phase -= 2.0 * std::f32::consts::PI;
        }
    }
}

fn fill_sine_int<T: Sample + cpal::FromSample<f32>>(
    data: &mut [T],
    channels: usize,
    sample_rate: f32,
    freq: f32,
    phase: &mut f32,
) {
    if freq <= 0.0 {
        let zero: T = T::from_sample(0.0);
        for s in data.iter_mut() {
            *s = zero;
        }
        return;
    }
    let step = freq * 2.0 * std::f32::consts::PI / sample_rate;
    for frame in data.chunks_mut(channels) {
        let v = phase.sin() * 0.25;
        let s_val: T = T::from_sample(v);
        for s in frame.iter_mut() {
            *s = s_val;
        }
        *phase += step;
        if *phase > 2.0 * std::f32::consts::PI {
            *phase -= 2.0 * std::f32::consts::PI;
        }
    }
}

/// Toca o tom em um device especifico (cria stream temporario, descarta no fim).
/// Util pra debug: itera por todos os outputs.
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
                fill_sine_f32(data, channels, sample_rate, f, &mut phase);
            },
            |err| eprintln!("[audio] stream error: {err}"),
            None,
        ),
        SampleFormat::I16 => device.build_output_stream(
            &stream_config,
            move |data: &mut [i16], _| {
                fill_sine_int(data, channels, sample_rate, f, &mut phase);
            },
            |err| eprintln!("[audio] stream error: {err}"),
            None,
        ),
        SampleFormat::U16 => device.build_output_stream(
            &stream_config,
            move |data: &mut [u16], _| {
                fill_sine_int(data, channels, sample_rate, f, &mut phase);
            },
            |err| eprintln!("[audio] stream error: {err}"),
            None,
        ),
        other => return Err(format!("sample format nao suportado: {other:?}")),
    }
    .map_err(|e| format!("build_output_stream: {e}"))?;
    stream.play().map_err(|e| format!("play: {e}"))?;
    sleep(Duration::from_millis(ms as u64));
    // drop(stream) implicito ao sair da fn
    Ok(())
}

/// Itera por todos os outputs. Em cada um abre stream, toca `freq` por `ms`, fecha.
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
        // gap curto entre devices pra voce ouvir separadamente
        sleep(Duration::from_millis(300));
    }
    eprintln!("[audio] varredura concluida");
}

/// Dispara um tom e retorna imediatamente. A duracao do som eh
/// controlada por uma thread auxiliar; se outro `play_tone` rodar
/// durante o tempo, ele assume o controle e o anterior nao zera a freq.
#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_PLAY_TONE(freq: f64, ms: i64) {
    if ms <= 0 {
        return;
    }
    let Some(ctx) = init() else {
        eprintln!("[audio] init() falhou; play_tone({freq},{ms}) ignorado");
        return;
    };
    let my_epoch = TONE_EPOCH.fetch_add(1, Ordering::Relaxed) + 1;
    {
        let mut f = ctx.freq.lock().unwrap();
        *f = freq as f32;
    }
    let freq_handle = Arc::clone(&ctx.freq);
    spawn(move || {
        sleep(Duration::from_millis(ms as u64));
        if TONE_EPOCH.load(Ordering::Relaxed) == my_epoch {
            let mut f = freq_handle.lock().unwrap();
            *f = 0.0;
        }
    });
}

/// Toca uma sine wave de `freq` Hz por `ms` milissegundos. Bloqueante.
#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_AUDIO_TONE(freq: f64, ms: i64) {
    if ms <= 0 {
        return;
    }
    let Some(ctx) = init() else {
        eprintln!("[audio] init() falhou; tone({freq},{ms}) ignorado");
        return;
    };
    eprintln!("[audio] tone freq={freq} ms={ms}");
    {
        let mut f = ctx.freq.lock().unwrap();
        *f = freq as f32;
    }
    sleep(Duration::from_millis(ms as u64));
    {
        let mut f = ctx.freq.lock().unwrap();
        *f = 0.0;
    }
    // referencia ao sample_rate so' pra evitar warning de campo nao usado
    let _ = ctx.sample_rate;
}
