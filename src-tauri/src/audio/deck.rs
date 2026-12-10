use std::f32::consts::PI;
use std::fs::File;
use std::path::Path;
use std::sync::Arc;
use parking_lot::Mutex;
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

use crate::state::TestToneMode;

pub const ENGINE_SAMPLE_RATE: u32 = 48000;

/// Decoded stereo audio buffer resampled to 48 kHz
#[derive(Clone)]
pub struct AudioClip {
    pub samples_l: Vec<f32>,
    pub samples_r: Vec<f32>,
    pub duration_sec: f32,
}

impl AudioClip {
    pub fn len(&self) -> usize {
        self.samples_l.len()
    }
}

/// Decode WAV, MP3, FLAC, OGG into stereo 48kHz f32 clip using Symphonia
pub fn decode_audio_file(path: &str) -> Result<AudioClip, String> {
    let file = File::open(path).map_err(|e| format!("Cannot open audio file: {}", e))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = Path::new(path).extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    let probed = symphonia::default::get_probe()
        .format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default())
        .map_err(|e| format!("Unsupported audio format: {}", e))?;

    let mut format = probed.format;
    let track = format
        .default_track()
        .ok_or_else(|| "No audio track found in file".to_string())?;
    let track_id = track.id;
    let src_rate = track.codec_params.sample_rate.unwrap_or(ENGINE_SAMPLE_RATE);
    let channels = track.codec_params.channels.map(|c| c.count()).unwrap_or(2);

    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| format!("Cannot initialize codec: {}", e))?;

    let mut raw_l = Vec::<f32>::new();
    let mut raw_r = Vec::<f32>::new();

    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(symphonia::core::errors::Error::IoError(_)) => break,
            Err(symphonia::core::errors::Error::ResetRequired) => continue,
            Err(_) => break,
        };
        if packet.track_id() != track_id {
            continue;
        }
        if let Ok(decoded) = decoder.decode(&packet) {
            let spec = *decoded.spec();
            let mut sample_buf = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
            sample_buf.copy_interleaved_ref(decoded);
            let samples = sample_buf.samples();
            if channels == 1 {
                for &s in samples {
                    raw_l.push(s);
                    raw_r.push(s);
                }
            } else {
                for frame in samples.chunks_exact(channels) {
                    raw_l.push(frame[0]);
                    raw_r.push(frame[1]);
                }
            }
        }
    }

    if raw_l.is_empty() {
        return Err("Audio file contained no decodable samples".to_string());
    }

    // Linear resample to 48000 Hz if needed
    let (samples_l, samples_r) = if src_rate != ENGINE_SAMPLE_RATE && src_rate > 0 {
        let ratio = src_rate as f64 / ENGINE_SAMPLE_RATE as f64;
        let out_len = ((raw_l.len() as f64) / ratio) as usize;
        let mut out_l = Vec::with_capacity(out_len);
        let mut out_r = Vec::with_capacity(out_len);
        for i in 0..out_len {
            let pos = i as f64 * ratio;
            let idx = (pos as usize).min(raw_l.len() - 1);
            let next = (idx + 1).min(raw_l.len() - 1);
            let frac = (pos - idx as f64) as f32;
            out_l.push(raw_l[idx] * (1.0 - frac) + raw_l[next] * frac);
            out_r.push(raw_r[idx] * (1.0 - frac) + raw_r[next] * frac);
        }
        (out_l, out_r)
    } else {
        (raw_l, raw_r)
    };

    let duration_sec = samples_l.len() as f32 / ENGINE_SAMPLE_RATE as f32;
    Ok(AudioClip { samples_l, samples_r, duration_sec })
}

/// Generate crisp built-in studio soundpad SFX clips so Soundpad works out of the box
pub fn synthesize_builtin_sfx(kind: &str) -> AudioClip {
    let fs = ENGINE_SAMPLE_RATE as f32;
    let mut l = Vec::new();
    let mut r = Vec::new();

    match kind {
        "chime" => {
            // 3-note broadcast chime (C5 -> E5 -> G5)
            let notes = [(523.25_f32, 0.0_f32), (659.25, 0.16), (783.99, 0.32)];
            let len = (fs * 1.15) as usize;
            l.resize(len, 0.0);
            r.resize(len, 0.0);
            for (freq, start_s) in notes {
                let start = (start_s * fs) as usize;
                for i in start..len {
                    let t = (i - start) as f32 / fs;
                    let env = (-t * 4.5).exp() * (1.0 - (-t * 180.0).exp());
                    let s = ((2.0 * PI * freq * t).sin() + 0.35 * (2.0 * PI * freq * 2.0 * t).sin()) * env * 0.28;
                    l[i] += s;
                    r[i] += s * 0.96;
                }
            }
        }
        "bleep" => {
            // Classic 1000 Hz broadcast censor bleep (0.45s)
            let len = (fs * 0.45) as usize;
            l.resize(len, 0.0);
            r.resize(len, 0.0);
            for i in 0..len {
                let t = i as f32 / fs;
                let fade = (i as f32 / 150.0).min(1.0) * ((len - i) as f32 / 150.0).min(1.0);
                let s = (2.0 * PI * 1000.0 * t).sin() * 0.45 * fade;
                l[i] = s;
                r[i] = s;
            }
        }
        "subdrop" => {
            // Cinematic sub-bass drop 110Hz -> 32Hz
            let len = (fs * 1.1) as usize;
            l.resize(len, 0.0);
            r.resize(len, 0.0);
            let mut phase = 0.0_f32;
            for i in 0..len {
                let t = i as f32 / fs;
                let freq = 32.0 + 95.0 * (-t * 3.8).exp();
                phase += 2.0 * PI * freq / fs;
                let env = (-t * 2.4).exp() * (1.0 - (-t * 250.0).exp());
                let s = phase.sin() * env * 0.65;
                l[i] = s;
                r[i] = s;
            }
        }
        "ping" => {
            // Clean crystal notification ping
            let len = (fs * 0.65) as usize;
            l.resize(len, 0.0);
            r.resize(len, 0.0);
            for i in 0..len {
                let t = i as f32 / fs;
                let env = (-t * 7.5).exp() * (1.0 - (-t * 300.0).exp());
                let s = ((2.0 * PI * 1174.66 * t).sin() * 0.6 + (2.0 * PI * 2349.32 * t).sin() * 0.25) * env * 0.4;
                l[i] = s;
                r[i] = s;
            }
        }
        "rimshot" => {
            // Crisp percussive click + short resonant snare snap
            let len = (fs * 0.25) as usize;
            l.resize(len, 0.0);
            r.resize(len, 0.0);
            let mut rng: u32 = 0x1234_5678;
            for i in 0..len {
                let t = i as f32 / fs;
                rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
                let noise = ((rng >> 9) as f32 / (1u32 << 23) as f32) * 2.0 - 1.0;
                let tone = (2.0 * PI * 420.0 * t).sin() * (-t * 35.0).exp();
                let snap = noise * (-t * 28.0).exp() * 0.45;
                let s = (tone * 0.65 + snap) * 0.6;
                l[i] = s;
                r[i] = s;
            }
        }
        _ => {
            // Synth brass chord hit (C major 7)
            let len = (fs * 0.85) as usize;
            l.resize(len, 0.0);
            r.resize(len, 0.0);
            let freqs = [261.63_f32, 329.63, 392.0, 493.88];
            for i in 0..len {
                let t = i as f32 / fs;
                let env = (-t * 3.2).exp() * (1.0 - (-t * 90.0).exp());
                let mut sum = 0.0_f32;
                for &f in &freqs {
                    let saw = ((f * t).fract() * 2.0 - 1.0) * 0.4 + (2.0 * PI * f * t).sin() * 0.6;
                    sum += saw;
                }
                let s = sum * 0.14 * env;
                l[i] = s;
                r[i] = s;
            }
        }
    }

    let duration_sec = l.len() as f32 / fs;
    AudioClip { samples_l: l, samples_r: r, duration_sec }
}

/// Real-time Tape Deck + Test Signal Generator + Polyphonic Soundpad Player
pub struct TapeDeckPlayer {
    pub clip: Option<Arc<AudioClip>>,
    pub position: usize,
    pub playing: bool,
    pub looping: bool,
    // Polyphonic soundpad voices: (clip, pos, gain_lin, routes)
    pub active_voices: Vec<(Arc<AudioClip>, usize, f32, [bool; 8])>,
    // Test tone generator state
    tone_phase: f32,
    sweep_t: f32,
    pink_b: [f32; 7],
    rng: u32,
}

impl Default for TapeDeckPlayer {
    fn default() -> Self {
        Self {
            clip: None,
            position: 0,
            playing: false,
            looping: false,
            active_voices: Vec::new(),
            tone_phase: 0.0,
            sweep_t: 0.0,
            pink_b: [0.0; 7],
            rng: 0x9E37_79B9,
        }
    }
}

impl TapeDeckPlayer {
    pub fn render_deck_block(
        &mut self,
        out_l: &mut [f32],
        out_r: &mut [f32],
        gain_lin: f32,
        test_tone: TestToneMode,
    ) -> f32 {
        out_l.fill(0.0);
        out_r.fill(0.0);
        let fs = ENGINE_SAMPLE_RATE as f32;

        // 1. Loaded file playback
        if self.playing {
            if let Some(clip) = &self.clip {
                let len = clip.len();
                for i in 0..out_l.len() {
                    if self.position >= len {
                        if self.looping && len > 0 {
                            self.position = 0;
                        } else {
                            self.playing = false;
                            break;
                        }
                    }
                    out_l[i] += clip.samples_l[self.position] * gain_lin;
                    out_r[i] += clip.samples_r[self.position] * gain_lin;
                    self.position += 1;
                }
            }
        }

        // 2. Test signal generator (great for checking EQ, FFT, and routing instantly!)
        match test_tone {
            TestToneMode::Off => {}
            TestToneMode::Sine440 => {
                for i in 0..out_l.len() {
                    self.tone_phase += 2.0 * PI * 440.0 / fs;
                    if self.tone_phase > 2.0 * PI { self.tone_phase -= 2.0 * PI; }
                    let s = self.tone_phase.sin() * 0.25 * gain_lin;
                    out_l[i] += s;
                    out_r[i] += s;
                }
            }
            TestToneMode::PinkNoise => {
                // Paul Kellet's refined pink noise filter
                for i in 0..out_l.len() {
                    self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
                    let white = ((self.rng >> 9) as f32 / (1u32 << 23) as f32) * 2.0 - 1.0;
                    self.pink_b[0] = 0.99886 * self.pink_b[0] + white * 0.0555179;
                    self.pink_b[1] = 0.99332 * self.pink_b[1] + white * 0.0750759;
                    self.pink_b[2] = 0.96900 * self.pink_b[2] + white * 0.1538520;
                    self.pink_b[3] = 0.86650 * self.pink_b[3] + white * 0.3104856;
                    self.pink_b[4] = 0.55000 * self.pink_b[4] + white * 0.5329522;
                    self.pink_b[5] = -0.7616 * self.pink_b[5] - white * 0.0168980;
                    let pink = (self.pink_b[0] + self.pink_b[1] + self.pink_b[2]
                        + self.pink_b[3] + self.pink_b[4] + self.pink_b[5]
                        + self.pink_b[6] + white * 0.5362) * 0.045 * gain_lin;
                    self.pink_b[6] = white * 0.115926;
                    out_l[i] += pink;
                    out_r[i] += pink;
                }
            }
            TestToneMode::Sweep => {
                // 4-second log sweep 40 Hz -> 14 kHz
                for i in 0..out_l.len() {
                    self.sweep_t = (self.sweep_t + 1.0 / fs) % 4.0;
                    let freq = 40.0 * (14000.0_f32 / 40.0).powf(self.sweep_t / 4.0);
                    self.tone_phase += 2.0 * PI * freq / fs;
                    if self.tone_phase > 2.0 * PI { self.tone_phase -= 2.0 * PI; }
                    let s = self.tone_phase.sin() * 0.25 * gain_lin;
                    out_l[i] += s;
                    out_r[i] += s;
                }
            }
        }

        let mut peak = 0.0_f32;
        for (&l, &r) in out_l.iter().zip(out_r.iter()) {
            peak = peak.max(l.abs().max(r.abs()));
        }
        peak
    }

    pub fn mix_soundpad_into_buses(&mut self, bus_l: &mut [Vec<f32>], bus_r: &mut [Vec<f32>]) {
        let block_len = bus_l[0].len();
        self.active_voices.retain_mut(|(clip, pos, gain, routes)| {
            let clip_len = clip.len();
            for i in 0..block_len {
                if *pos >= clip_len {
                    return false;
                }
                let sl = clip.samples_l[*pos] * *gain;
                let sr = clip.samples_r[*pos] * *gain;
                for b in 0..8 {
                    if routes[b] {
                        bus_l[b][i] += sl;
                        bus_r[b][i] += sr;
                    }
                }
                *pos += 1;
            }
            *pos < clip_len
        });
    }

    pub fn position_sec(&self) -> f32 {
        self.position as f32 / ENGINE_SAMPLE_RATE as f32
    }

    pub fn duration_sec(&self) -> f32 {
        self.clip.as_ref().map(|c| c.duration_sec).unwrap_or(0.0)
    }
}

/// Real-time WAV Recorder writing 32-bit float stereo WAV files cleanly
pub struct WavRecorder {
    writer: Option<hound::WavWriter<std::io::BufWriter<File>>>,
    pub active_file: Option<String>,
    pub frames_written: u64,
}

impl Default for WavRecorder {
    fn default() -> Self {
        Self { writer: None, active_file: None, frames_written: 0 }
    }
}

impl WavRecorder {
    pub fn start(&mut self, output_dir: &str) -> Result<String, String> {
        self.stop();
        std::fs::create_dir_all(output_dir)
            .map_err(|e| format!("Cannot create recording directory: {}", e))?;
        let stamp = chrono::Local::now().format("%Y-%m-%d_%H-%M-%S");
        let filepath = Path::new(output_dir).join(format!("EasySound_{}.wav", stamp));
        let path_str = filepath.to_string_lossy().to_string();

        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: ENGINE_SAMPLE_RATE,
            bits_per_sample: 32,
            sample_format: hound::SampleFormat::Float,
        };
        let writer = hound::WavWriter::create(&filepath, spec)
            .map_err(|e| format!("Cannot create WAV file: {}", e))?;
        self.writer = Some(writer);
        self.active_file = Some(path_str.clone());
        self.frames_written = 0;
        Ok(path_str)
    }

    pub fn push_block(&mut self, buf_l: &[f32], buf_r: &[f32]) {
        if let Some(w) = &mut self.writer {
            for (&l, &r) in buf_l.iter().zip(buf_r.iter()) {
                let _ = w.write_sample(l.clamp(-1.0, 1.0));
                let _ = w.write_sample(r.clamp(-1.0, 1.0));
            }
            self.frames_written += buf_l.len() as u64;
        }
    }

    pub fn stop(&mut self) -> Option<String> {
        if let Some(w) = self.writer.take() {
            let _ = w.finalize();
        }
        self.frames_written = 0;
        self.active_file.take()
    }

    pub fn is_recording(&self) -> bool {
        self.writer.is_some()
    }

    pub fn duration_sec(&self) -> f32 {
        self.frames_written as f32 / ENGINE_SAMPLE_RATE as f32
    }
}

pub type SharedDeck = Arc<Mutex<TapeDeckPlayer>>;
pub type SharedRecorder = Arc<Mutex<WavRecorder>>;
