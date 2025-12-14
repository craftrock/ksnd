use anyhow::Result;
use cpal::BufferSize;
use rodio::buffer::SamplesBuffer;
use rodio::{Decoder, OutputStream, OutputStreamBuilder, Source};
use std::io::Cursor;
use std::sync::Arc;

/// Available sound profiles
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundProfile {
    Click,
    MxRed,
    MxBlue,
    MxBrown,
}

impl SoundProfile {
    pub fn name(&self) -> &'static str {
        match self {
            SoundProfile::Click => "Click (default)",
            SoundProfile::MxRed => "Cherry MX Red (linear)",
            SoundProfile::MxBlue => "Cherry MX Blue (clicky)",
            SoundProfile::MxBrown => "Cherry MX Brown (tactile)",
        }
    }

    pub fn all() -> &'static [SoundProfile] {
        &[
            SoundProfile::Click,
            SoundProfile::MxRed,
            SoundProfile::MxBlue,
            SoundProfile::MxBrown,
        ]
    }
}

/// Pre-decoded sound samples ready for instant playback
struct PreloadedSound {
    samples: Arc<Vec<f32>>,
    sample_rate: u32,
    channels: u16,
}

impl PreloadedSound {
    fn from_bytes(bytes: &[u8]) -> Result<Self> {
        let cursor = Cursor::new(bytes.to_vec());
        let decoder = Decoder::new(cursor)?;

        let sample_rate = decoder.sample_rate();
        let channels = decoder.channels();
        // In rodio 0.21, Sample is already f32
        let samples: Vec<f32> = decoder.collect();

        Ok(Self {
            samples: Arc::new(samples),
            sample_rate,
            channels,
        })
    }

    fn to_source(&self) -> SamplesBuffer {
        SamplesBuffer::new(self.channels, self.sample_rate, (*self.samples).clone())
    }
}

/// Audio engine with pre-loaded sounds for low-latency playback
pub struct AudioEngine {
    _stream: OutputStream,
    mixer: rodio::mixer::Mixer,
    sounds: Vec<PreloadedSound>,
    active_sound: usize,
}

impl AudioEngine {
    /// Create a new audio engine with all embedded sounds
    pub fn new(profile: SoundProfile) -> Result<Self> {
        // Embed all sounds at compile time
        const CLICK_WAV: &[u8] = include_bytes!("../assets/click.wav");
        const MX_RED_WAV: &[u8] = include_bytes!("../assets/mx_red.wav");
        const MX_BLUE_WAV: &[u8] = include_bytes!("../assets/mx_blue.wav");
        const MX_BROWN_WAV: &[u8] = include_bytes!("../assets/mx_brown.wav");

        // Pre-decode all sounds
        let sounds = vec![
            PreloadedSound::from_bytes(CLICK_WAV)?,
            PreloadedSound::from_bytes(MX_RED_WAV)?,
            PreloadedSound::from_bytes(MX_BLUE_WAV)?,
            PreloadedSound::from_bytes(MX_BROWN_WAV)?,
        ];

        // Open low-latency audio stream
        // BufferSize::Fixed(512) gives us ~10ms latency at 48kHz
        let stream = OutputStreamBuilder::from_default_device()?
            .with_buffer_size(BufferSize::Fixed(512))
            .open_stream()?;

        let mixer = stream.mixer().clone();

        let active_sound = match profile {
            SoundProfile::Click => 0,
            SoundProfile::MxRed => 1,
            SoundProfile::MxBlue => 2,
            SoundProfile::MxBrown => 3,
        };

        Ok(Self {
            _stream: stream,
            mixer,
            sounds,
            active_sound,
        })
    }

    /// Play the active sound (non-blocking, ~<1ms overhead)
    pub fn play(&self) {
        self.mixer.add(self.sounds[self.active_sound].to_source());
    }
}
