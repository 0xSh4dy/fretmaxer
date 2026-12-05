use std::{
    fmt,
    sync::{Arc, Mutex},
};

use crate::utils::ringbuf;

use cpal::{
    SampleFormat, Stream,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};

pub const DEFAULT_SAMPLE_RATE: u32 = 44_100;
pub const SAMPLE_RATES: [u32; 10] = [
    8_000, 11_025, 16_000, 22_050, 24_000, 32_000, 44_100, 48_000, 88_200, 96_000,
];
const BUFFER_TIME_SEC: usize = 3;
pub const MAX_SAMPLES: usize = DEFAULT_SAMPLE_RATE as usize * BUFFER_TIME_SEC;

#[derive(Clone, Copy)]
pub enum AudioMode {
    Stereo,
    Mono,
}

pub struct RecordedAudioInfo {
    pub data: ringbuf::Ringbuffer<f32, MAX_SAMPLES>,
    pub mode: AudioMode,
    pub sample_rate: u32,
    /// Absolute index of the first sample written at `sample_rate`.
    pub stream_start: u64,
}

impl Default for RecordedAudioInfo {
    fn default() -> Self {
        Self {
            data: ringbuf::Ringbuffer::new(),
            mode: AudioMode::Mono,
            sample_rate: DEFAULT_SAMPLE_RATE,
            stream_start: 0,
        }
    }
}

impl fmt::Display for RecordedAudioInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mode = match self.mode {
            AudioMode::Stereo => "stereo",
            AudioMode::Mono => "mono",
        };
        writeln!(f, "Mode: {mode}")?;
        writeln!(f, "Sample rate: {} Hz", self.sample_rate)?;
        writeln!(f, "Data: {}", self.data)
    }
}

pub fn default_sample_rate() -> u32 {
    cpal::default_host()
        .default_input_device()
        .and_then(|device| device.default_input_config().ok())
        .map(|config| config.sample_rate())
        .unwrap_or(DEFAULT_SAMPLE_RATE)
}

pub fn record_audio(
    buffer: Arc<Mutex<RecordedAudioInfo>>,
    sample_rate: u32,
) -> Result<Stream, Box<dyn std::error::Error + Send + Sync>> {
    let host = cpal::default_host();
    let device = host.default_input_device().ok_or("No input device found")?;
    let supported_config = device.default_input_config()?;
    let sample_format = supported_config.sample_format();
    let mut config = supported_config.config();
    config.sample_rate = sample_rate;

    let channels = config.channels as usize;
    if !matches!(channels, 1 | 2) {
        return Err("Only stereo and mono audio are supported as of now".into());
    }

    let rate_supported = device
        .supported_input_configs()
        .map(|configs| {
            let ranges: Vec<_> = configs.collect();
            if ranges.is_empty() {
                // Some backends report no ranges; let the stream build decide.
                return true;
            }
            ranges.into_iter().any(|range| {
                range.channels() == config.channels
                    && range.sample_format() == sample_format
                    && range.min_sample_rate() <= sample_rate
                    && sample_rate <= range.max_sample_rate()
            })
        })
        .unwrap_or(true);
    if !rate_supported {
        return Err(format!("input device does not support {sample_rate} Hz").into());
    }

    // Capture the write position before the stream can produce samples.
    let (start_index, previous) = match buffer.lock() {
        Ok(info) => (
            info.data.written(),
            Some((info.mode, info.sample_rate, info.stream_start)),
        ),
        Err(_) => (0, None),
    };
    let callback_buffer = Arc::clone(&buffer);

    let stream = match sample_format {
        SampleFormat::F32 => device.build_input_stream(
            config,
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                let Ok(mut info) = callback_buffer.try_lock() else {
                    return;
                };

                for frame in data.chunks_exact(channels) {
                    let mono = frame.iter().sum::<f32>() / channels as f32;
                    info.data.append(mono);
                }
            },
            move |err| {
                eprintln!("Stream error: {}", err);
            },
            None,
        )?,
        _ => return Err("Sample format not supported".into()),
    };

    if let Ok(mut info) = buffer.lock() {
        info.mode = if channels == 1 {
            AudioMode::Mono
        } else {
            AudioMode::Stereo
        };
        info.sample_rate = sample_rate;
        info.stream_start = start_index;
    }

    if let Err(err) = stream.play() {
        if let (Ok(mut info), Some((mode, rate, start))) = (buffer.lock(), previous) {
            info.mode = mode;
            info.sample_rate = rate;
            info.stream_start = start;
        }
        return Err(err.into());
    }
    Ok(stream)
}
