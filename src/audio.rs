use std::{fmt, sync::{Arc, Mutex}};

use crate::utils::ringbuf;

use cpal::{
    SampleFormat, Stream,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};

const SAMPLE_RATE: usize = 44_100;
const BUFFER_TIME_SEC: usize = 3;
const MAX_SAMPLES: usize = SAMPLE_RATE * BUFFER_TIME_SEC;

#[derive(Clone, Copy)]
pub enum AudioMode {
    Stereo,
    Mono,
}

pub struct RecordedAudioInfo {
    pub data: ringbuf::Ringbuffer<f32, MAX_SAMPLES>,
    pub mode: AudioMode,
}

impl Default for RecordedAudioInfo {
    fn default() -> Self {
        Self {
            data: ringbuf::Ringbuffer::new(),
            mode: AudioMode::Mono,
        }
    }
}

impl fmt::Display for RecordedAudioInfo{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let res = match self.mode{
            AudioMode::Stereo => "stereo",
            AudioMode::Mono => "mono"
        };
        writeln!(f,"Mode: {}",res)?;
        writeln!(f,"Data: {}",self.data)
    }
}

pub fn record_audio(
    buffer: Arc<Mutex<RecordedAudioInfo>>,
) -> Result<Stream, Box<dyn std::error::Error + Send + Sync>> {
    let host = cpal::default_host();
    let device = host.default_input_device().ok_or("No input device found")?;
    let supported_config = device.default_input_config()?;
    let sample_format = supported_config.sample_format();
    let mut config = supported_config.config();
    config.sample_rate = SAMPLE_RATE as u32;

    let channels = config.channels as usize;
    if !matches!(channels, 1 | 2) {
        return Err("Only stereo and mono audio are supported as of now".into());
    }

    if let Ok(mut info) = buffer.lock() {
        info.mode = if channels == 1 {
            AudioMode::Mono
        } else {
            AudioMode::Stereo
        };
    }

    let stream = match sample_format {
        SampleFormat::F32 => device.build_input_stream(
            config,
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                let Ok(mut info) = buffer.try_lock() else {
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

    stream.play()?;
    Ok(stream)
}
