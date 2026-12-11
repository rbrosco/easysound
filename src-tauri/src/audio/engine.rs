use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use parking_lot::{Mutex, RwLock};
use rtrb::{Consumer, Producer, RingBuffer};
use tauri::{AppHandle, Emitter};

use crate::audio::deck::{
    decode_audio_file, synthesize_builtin_sfx, AudioClip, SharedDeck, SharedRecorder,
    TapeDeckPlayer, WavRecorder, ENGINE_SAMPLE_RATE,
};
use crate::audio::ai::{
    loudness::LoudnessNormalizer, mastering::MasteringChain, speech_music::Classification, AiChain,
    AiFunction, StemGains,
};
use crate::audio::dsp::{
    apply_bus_mode, db_to_lin, lin_to_db, AutoDuckerDsp, BusEq15, FreeverbDsp, LookaheadLimiter,
    MicCalibrator, SpatialEnhancerDsp, SpectrumAnalyzer, StereoDelayDsp, StripDsp, SyncDelayDsp,
};
use crate::audio::io_backend::{capture_worker, pipe_playback_worker, playback_worker};
use crate::audio::pulse_ctl::{list_audio_devices, VirtualDeviceManager};
use crate::presets;
use crate::state::{AudioTelemetry, MixerState, NUM_BUSES, NUM_STRIPS};

pub const BLOCK_SIZE: usize = 256; // 5.33 ms @ 48 kHz
const RING_FLOATS: usize = BLOCK_SIZE * 2 * 24; // ~128 ms smooth jitter cushion

struct StreamHandle {
    device: Option<String>,
    stop_flag: Arc<AtomicBool>,
}

struct InputSlot {
    consumer: Option<Consumer<f32>>,
    handle: Option<StreamHandle>,
}

struct OutputSlot {
    producer: Option<Producer<f32>>,
    handle: Option<StreamHandle>,
}

pub struct AudioEngine {
    pub state: Arc<RwLock<MixerState>>,
    pub deck: SharedDeck,
    pub recorder: SharedRecorder,
    pub sfx_cache: Arc<Mutex<HashMap<String, Arc<AudioClip>>>>,
    pub cough_mute: Arc<AtomicBool>,
    pub calibrator: Arc<Mutex<MicCalibrator>>,
    virtual_mgr: Arc<Mutex<VirtualDeviceManager>>,
    inputs: Arc<Mutex<Vec<InputSlot>>>,
    outputs: Arc<Mutex<Vec<OutputSlot>>>,
    running: Arc<AtomicBool>,
}

impl AudioEngine {
    pub fn new(initial_state: MixerState) -> Self {
        let mut sfx_map = HashMap::new();
        for key in ["chime", "bleep", "subdrop", "ping", "rimshot", "brass"] {
            sfx_map.insert(key.to_string(), Arc::new(synthesize_builtin_sfx(key)));
        }

        let inputs = (0..NUM_STRIPS)
            .map(|_| InputSlot { consumer: None, handle: None })
            .collect();
        let outputs = (0..NUM_BUSES)
            .map(|_| OutputSlot { producer: None, handle: None })
            .collect();

        Self {
            state: Arc::new(RwLock::new(initial_state)),
            deck: Arc::new(Mutex::new(TapeDeckPlayer::default())),
            recorder: Arc::new(Mutex::new(WavRecorder::default())),
            sfx_cache: Arc::new(Mutex::new(sfx_map)),
            cough_mute: Arc::new(AtomicBool::new(false)),
            calibrator: Arc::new(Mutex::new(MicCalibrator::new(ENGINE_SAMPLE_RATE as f32))),
            virtual_mgr: Arc::new(Mutex::new(VirtualDeviceManager::default())),
            inputs: Arc::new(Mutex::new(inputs)),
            outputs: Arc::new(Mutex::new(outputs)),
            running: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn start(&self, app_handle: AppHandle) {
        if self.running.swap(true, Ordering::SeqCst) {
            return;
        }

        // 1. Ensure PipeWire/PulseAudio virtual sinks (VAIO, AUX, VAIO3) and virtual mics (B1, B2, B3)
        {
            let mut vm = self.virtual_mgr.lock();
            if let Err(e) = vm.ensure_virtual_devices() {
                log::warn!("Virtual device initialization warning: {}", e);
            }
        }

        // 2. Auto-assign default hardware output to A1 and default hardware mic to IN1 if unassigned
        {
            let snapshot = list_audio_devices();
            let mut st = self.state.write();

            if st.buses[0].device_name.is_none() {
                if let Some(dev) = snapshot
                    .output_devices
                    .iter()
                    .find(|d| d.is_default && !d.is_easysound)
                    .or_else(|| snapshot.output_devices.iter().find(|d| !d.is_easysound))
                {
                    st.buses[0].device_name = Some(dev.name.clone());
                }
            }

            if st.strips[0].device_name.is_none() {
                if let Some(dev) = snapshot
                    .input_devices
                    .iter()
                    .find(|d| d.is_default && !d.is_easysound)
                    .or_else(|| snapshot.input_devices.iter().find(|d| !d.is_easysound))
                {
                    st.strips[0].device_name = Some(dev.name.clone());
                }
            }

            #[cfg(target_os = "linux")]
            {
                // Ensure virtual input/output device bindings stay accurate on PipeWire/PulseAudio
                st.strips[5].device_name = Some("easysound_vaio.monitor".into());
                st.strips[6].device_name = Some("easysound_aux.monitor".into());
                st.strips[7].device_name = Some("easysound_vaio3.monitor".into());
                st.strips[8].device_name = Some("easysound_game.monitor".into());
                st.buses[5].device_name = Some("pipe:b1".into());
                st.buses[6].device_name = Some("pipe:b2".into());
                st.buses[7].device_name = Some("pipe:b3".into());
            }

            #[cfg(not(target_os = "linux"))]
            {
                // On Windows/macOS, map virtual strips only if a virtual cable exists
                let cables_in: Vec<String> = snapshot
                    .input_devices
                    .iter()
                    .filter(|d| {
                        let lo = d.name.to_lowercase();
                        lo.contains("cable output") || lo.contains("virtual")
                    })
                    .map(|d| d.name.clone())
                    .collect();
                st.strips[5].device_name = cables_in.first().cloned();
                st.strips[6].device_name = cables_in.get(1).cloned();
                st.strips[7].device_name = cables_in.get(2).cloned();
                st.strips[8].device_name = cables_in.get(3).cloned();
                st.buses[5].device_name = Some("pipe:b1".into());
                st.buses[6].device_name = Some("pipe:b2".into());
                st.buses[7].device_name = Some("pipe:b3".into());
            }
        }

        // 3. Spawn initial PulseAudio capture/playback workers
        self.sync_device_streams();

        // 4. Spawn Master Real-Time DSP Mixer Thread
        let state = Arc::clone(&self.state);
        let deck = Arc::clone(&self.deck);
        let recorder = Arc::clone(&self.recorder);
        let inputs = Arc::clone(&self.inputs);
        let outputs = Arc::clone(&self.outputs);
        let running = Arc::clone(&self.running);
        let cough_mute = Arc::clone(&self.cough_mute);
        let calibrator = Arc::clone(&self.calibrator);

        thread::Builder::new()
            .name("easysound-dsp".into())
            .spawn(move || {
                run_dsp_loop(
                    state,
                    deck,
                    recorder,
                    inputs,
                    outputs,
                    running,
                    cough_mute,
                    calibrator,
                    app_handle,
                );
            })
            .expect("Failed to spawn EasySound DSP thread");
    }

    pub fn sync_device_streams(&self) {
        let st = self.state.read().clone();

        // Reconcile 8 Input capture streams
        {
            let mut in_slots = self.inputs.lock();
            for i in 0..NUM_STRIPS {
                let desired = st.strips[i].device_name.clone();
                let current = in_slots[i].handle.as_ref().and_then(|h| h.device.clone());
                if desired != current {
                    // Stop old worker if any
                    if let Some(old) = in_slots[i].handle.take() {
                        old.stop_flag.store(true, Ordering::SeqCst);
                    }
                    in_slots[i].consumer = None;

                    if let Some(dev_name) = desired {
                        if !dev_name.is_empty() {
                            let (prod, cons) = RingBuffer::<f32>::new(RING_FLOATS);
                            let stop = Arc::new(AtomicBool::new(false));
                            let stop_c = Arc::clone(&stop);
                            let dev_c = dev_name.clone();
                            let stream_label = format!("EasySound In {}", i + 1);
                            thread::Builder::new()
                                .name(format!("es-cap-{}", i))
                                .spawn(move || capture_worker(dev_c, stream_label, prod, stop_c))
                                .ok();
                            in_slots[i].consumer = Some(cons);
                            in_slots[i].handle = Some(StreamHandle {
                                device: Some(dev_name),
                                stop_flag: stop,
                            });
                        }
                    }
                }
            }
        }

        // Reconcile 8 Output playback streams
        {
            let mut out_slots = self.outputs.lock();
            for b in 0..NUM_BUSES {
                let desired = st.buses[b].device_name.clone();
                let current = out_slots[b].handle.as_ref().and_then(|h| h.device.clone());
                if desired != current {
                    if let Some(old) = out_slots[b].handle.take() {
                        old.stop_flag.store(true, Ordering::SeqCst);
                    }
                    out_slots[b].producer = None;

                    if let Some(dev_name) = desired {
                        if !dev_name.is_empty() {
                            let (prod, cons) = RingBuffer::<f32>::new(RING_FLOATS);
                            let stop = Arc::new(AtomicBool::new(false));
                            let stop_c = Arc::clone(&stop);
                            let dev_c = dev_name.clone();
                            let stream_label = format!("EasySound {}", st.buses[b].label);
                            if let Some(tag) = dev_c.strip_prefix("pipe:").map(|s| s.to_string()) {
                                thread::Builder::new()
                                    .name(format!("es-pipe-{}", b))
                                    .spawn(move || pipe_playback_worker(tag, cons, stop_c))
                                    .ok();
                            } else {
                                thread::Builder::new()
                                    .name(format!("es-play-{}", b))
                                    .spawn(move || playback_worker(dev_c, stream_label, cons, stop_c))
                                    .ok();
                            }
                            out_slots[b].producer = Some(prod);
                            out_slots[b].handle = Some(StreamHandle {
                                device: Some(dev_name),
                                stop_flag: stop,
                            });
                        }
                    }
                }
            }
        }
    }

    pub fn load_deck_file(&self, path: &str) -> Result<(String, f32), String> {
        let clip = decode_audio_file(path)?;
        let dur = clip.duration_sec;
        let title = std::path::Path::new(path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Audio File")
            .to_string();
        {
            let mut d = self.deck.lock();
            d.clip = Some(Arc::new(clip));
            d.position = 0;
            d.playing = true;
        }
        {
            let mut st = self.state.write();
            st.deck.loaded_file = Some(path.to_string());
            st.deck.title = title.clone();
        }
        Ok((title, dur))
    }

    pub fn trigger_soundpad(&self, slot_idx: usize) -> Result<(), String> {
        let slot = {
            let st = self.state.read();
            st.soundpad.get(slot_idx).cloned()
        }
        .ok_or_else(|| "Invalid soundpad slot".to_string())?;

        let clip: Option<Arc<AudioClip>> = if let Some(path) = &slot.file_path {
            let mut cache = self.sfx_cache.lock();
            if let Some(c) = cache.get(path) {
                Some(Arc::clone(c))
            } else {
                let decoded = Arc::new(decode_audio_file(path)?);
                cache.insert(path.clone(), Arc::clone(&decoded));
                Some(decoded)
            }
        } else if let Some(builtin) = &slot.builtin_sfx {
            let cache = self.sfx_cache.lock();
            cache.get(builtin).cloned()
        } else {
            None
        };

        if let Some(c) = clip {
            let gain = db_to_lin(slot.gain_db);
            let mut d = self.deck.lock();
            if d.active_voices.len() < 16 {
                d.active_voices.push((c, 0, gain, slot.routes));
            }
        }
        Ok(())
    }

    pub fn restart_virtual_devices(&self) -> Result<bool, String> {
        // Disconnect virtual streams first
        {
            let mut in_slots = self.inputs.lock();
            for i in 5..NUM_STRIPS {
                if let Some(old) = in_slots[i].handle.take() {
                    old.stop_flag.store(true, Ordering::SeqCst);
                }
                in_slots[i].consumer = None;
            }
            let mut out_slots = self.outputs.lock();
            for b in 5..NUM_BUSES {
                if let Some(old) = out_slots[b].handle.take() {
                    old.stop_flag.store(true, Ordering::SeqCst);
                }
                out_slots[b].producer = None;
            }
        }
        thread::sleep(Duration::from_millis(80));
        let ready = {
            let mut vm = self.virtual_mgr.lock();
            vm.ensure_virtual_devices()?
        };
        self.sync_device_streams();
        Ok(ready)
    }

    pub fn shutdown(&self) {
        self.running.store(false, Ordering::SeqCst);
        {
            let mut rec = self.recorder.lock();
            rec.stop();
        }
        {
            let mut in_slots = self.inputs.lock();
            for slot in in_slots.iter_mut() {
                if let Some(h) = slot.handle.take() {
                    h.stop_flag.store(true, Ordering::SeqCst);
                }
                slot.consumer = None;
            }
        }
        {
            let mut out_slots = self.outputs.lock();
            for slot in out_slots.iter_mut() {
                if let Some(h) = slot.handle.take() {
                    h.stop_flag.store(true, Ordering::SeqCst);
                }
                slot.producer = None;
            }
        }
        thread::sleep(Duration::from_millis(80));
        let mut vm = self.virtual_mgr.lock();
        vm.cleanup_virtual_devices();
    }
}

fn run_dsp_loop(
    state: Arc<RwLock<MixerState>>,
    deck: SharedDeck,
    recorder: SharedRecorder,
    inputs: Arc<Mutex<Vec<InputSlot>>>,
    outputs: Arc<Mutex<Vec<OutputSlot>>>,
    running: Arc<AtomicBool>,
    cough_mute: Arc<AtomicBool>,
    calibrator: Arc<Mutex<MicCalibrator>>,
    app_handle: AppHandle,
) {
    let fs = ENGINE_SAMPLE_RATE as f32;
    let block_dur = Duration::from_nanos((BLOCK_SIZE as u64 * 1_000_000_000) / ENGINE_SAMPLE_RATE as u64);

    let mut strip_dsps: Vec<StripDsp> = (0..NUM_STRIPS)
        .map(|_i| StripDsp::new(fs, true))
        .collect();
    let mut strip_sync_delays: Vec<SyncDelayDsp> =
        (0..NUM_STRIPS).map(|_| SyncDelayDsp::new(fs)).collect();
    let mut bus_eqs: Vec<BusEq15> = (0..NUM_BUSES).map(|_| BusEq15::new(fs)).collect();
    let mut bus_sync_delays: Vec<SyncDelayDsp> =
        (0..NUM_BUSES).map(|_| SyncDelayDsp::new(fs)).collect();
    let mut bus_limiters: Vec<LookaheadLimiter> =
        (0..NUM_BUSES).map(|_| LookaheadLimiter::new(fs)).collect();
    let mut bus_spatial: Vec<SpatialEnhancerDsp> =
        (0..NUM_BUSES).map(|_| SpatialEnhancerDsp::new(fs)).collect();
    let mut bus_smooth_gain = [1.0_f32; NUM_BUSES];
    let mut master_smooth_gain = 1.0_f32;
    let mut reverb = FreeverbDsp::new(fs);
    let mut delay = StereoDelayDsp::new(fs);
    let mut ducker = AutoDuckerDsp::new(fs);
    let mut analyzer = SpectrumAnalyzer::new(fs);
    let mut strip_ai: Vec<AiChain> = (0..NUM_STRIPS).map(|_| AiChain::new(fs)).collect();
    let mut bus_master_ai: Vec<MasteringChain> =
        (0..NUM_BUSES).map(|_| MasteringChain::new(fs)).collect();
    let mut bus_master_loudness: Vec<LoudnessNormalizer> =
        (0..NUM_BUSES).map(|_| LoudnessNormalizer::new(fs)).collect();

    // Pre-allocated working buffers (zero heap allocation inside real-time loop!)
    let mut strip_raw_l = vec![vec![0.0_f32; BLOCK_SIZE]; NUM_STRIPS];
    let mut strip_raw_r = vec![vec![0.0_f32; BLOCK_SIZE]; NUM_STRIPS];
    let mut strip_proc_l = vec![vec![0.0_f32; BLOCK_SIZE]; NUM_STRIPS];
    let mut strip_proc_r = vec![vec![0.0_f32; BLOCK_SIZE]; NUM_STRIPS];

    let mut rev_in_l = vec![0.0_f32; BLOCK_SIZE];
    let mut rev_in_r = vec![0.0_f32; BLOCK_SIZE];
    let mut rev_out_l = vec![0.0_f32; BLOCK_SIZE];
    let mut rev_out_r = vec![0.0_f32; BLOCK_SIZE];

    let mut del_in_l = vec![0.0_f32; BLOCK_SIZE];
    let mut del_in_r = vec![0.0_f32; BLOCK_SIZE];
    let mut del_out_l = vec![0.0_f32; BLOCK_SIZE];
    let mut del_out_r = vec![0.0_f32; BLOCK_SIZE];

    let mut bus_l = vec![vec![0.0_f32; BLOCK_SIZE]; NUM_BUSES];
    let mut bus_r = vec![vec![0.0_f32; BLOCK_SIZE]; NUM_BUSES];
    let mut master_l = vec![0.0_f32; BLOCK_SIZE];
    let mut master_r = vec![0.0_f32; BLOCK_SIZE];

    let mut deck_l = vec![0.0_f32; BLOCK_SIZE];
    let mut deck_r = vec![0.0_f32; BLOCK_SIZE];
    let mut interleaved = vec![0.0_f32; BLOCK_SIZE * 2];

    // Peak telemetry accumulators across telemetry intervals
    let mut tel_strip_l = [0.0_f32; NUM_STRIPS];
    let mut tel_strip_r = [0.0_f32; NUM_STRIPS];
    let mut tel_strip_gr = [0.0_f32; NUM_STRIPS];
    let mut tel_strip_vad = [0.0_f32; NUM_STRIPS];
    let mut tel_bus_l = [0.0_f32; NUM_BUSES];
    let mut tel_bus_r = [0.0_f32; NUM_BUSES];
    let mut tel_bus_clip = [false; NUM_BUSES];
    let mut tel_master_l = 0.0_f32;
    let mut tel_master_r = 0.0_f32;
    let mut tel_master_clip = false;
    let mut tel_deck_peak = 0.0_f32;
    let mut tel_strip_ai_class = [0u8; NUM_STRIPS];
    let mut tel_strip_ai_lufs = [-70.0_f32; NUM_STRIPS];
    let mut tel_master_ai_lufs = -70.0_f32;
    let mut tel_master_ai_gain_db = 0.0_f32;
    let mut tel_master_limiter_gr = 0.0_f32;
    let mut block_counter: u32 = 0;
    let mut cpu_ema = 0.0_f32;

    let mut next_tick = Instant::now();

    while running.load(Ordering::Relaxed) {
        let loop_start = Instant::now();
        let st = state.read().clone();

        // 1. Pull raw input blocks from all 8 capture ring buffers
        {
            let mut in_slots = inputs.lock();
            for i in 0..NUM_STRIPS {
                strip_raw_l[i].fill(0.0);
                strip_raw_r[i].fill(0.0);
                if let Some(cons) = &mut in_slots[i].consumer {
                    // Only trim excess input latency if >12 blocks (~64ms) to absorb PipeWire 1024-frame quantums cleanly
                    let avail = cons.slots();
                    if avail > BLOCK_SIZE * 2 * 12 {
                        let drop_frames = ((avail - BLOCK_SIZE * 2 * 4) / 2) * 2;
                        if let Ok(c) = cons.read_chunk(drop_frames) {
                            c.commit_all();
                        }
                    }
                    if cons.slots() >= BLOCK_SIZE * 2 {
                        if let Ok(chunk) = cons.read_chunk(BLOCK_SIZE * 2) {
                            let (s1, s2) = chunk.as_slices();
                            for f in 0..BLOCK_SIZE {
                                let idx_l = f * 2;
                                let idx_r = idx_l + 1;
                                strip_raw_l[i][f] = if idx_l < s1.len() { s1[idx_l] } else { s2[idx_l - s1.len()] };
                                strip_raw_r[i][f] = if idx_r < s1.len() { s1[idx_r] } else { s2[idx_r - s1.len()] };
                            }
                            chunk.commit_all();
                        }
                    }
                }
            }
        }

        // 1b. Run 5-second Automatic Microphone Calibration if active
        let (cal_strip_id, cal_progress, cal_finished) = {
            let mut cal = calibrator.lock();
            if let Some(sid) = cal.active_strip {
                let sid_clamped = sid.min(NUM_STRIPS - 1);
                let finished = cal.push_block(&strip_raw_l[sid_clamped], &strip_raw_r[sid_clamped]);
                (sid_clamped as i8, cal.progress(), finished)
            } else {
                (-1_i8, 0.0_f32, None)
            }
        };
        if let Some(res) = cal_finished {
            let snapshot = {
                let mut st_w = state.write();
                if let Some(s) = st_w.strips.get_mut(res.strip_id) {
                    s.gain_db = res.gain_db;
                    s.hpf_hz = res.hpf_hz;
                    s.gate = res.gate;
                    s.compressor = res.compressor;
                    s.deesser = res.deesser;
                    s.warmth = res.warmth;
                    s.rnnoise_enabled = res.rnnoise_enabled;
                    s.rnnoise_mix = res.rnnoise_mix;
                    s.bypass_fx = false;
                }
                st_w.clone()
            };
            let _ = presets::save_persisted_state(&snapshot);
            let _ = app_handle.emit("state-synced", &snapshot);
            let _ = app_handle.emit("mic-calibration-done", &res);
        }

        // 2. Sidechain Auto-Ducker detection from trigger strip
        let trig = st.fx.ducker.trigger_strip.min(NUM_STRIPS - 1);
        let (duck_lin, duck_gr_db) = ducker.update_block(
            &strip_raw_l[trig],
            &strip_raw_r[trig],
            st.fx.ducker.enabled,
            st.fx.ducker.threshold_db,
            st.fx.ducker.duck_depth_db,
            st.fx.ducker.attack_ms,
            st.fx.ducker.release_ms,
        );

        // 3. Process all 8 Input Strip DSP chains
        let any_solo = st.strips.iter().any(|s| s.solo);
        rev_in_l.fill(0.0);
        rev_in_r.fill(0.0);
        del_in_l.fill(0.0);
        del_in_r.fill(0.0);

        let cough_active = cough_mute.load(Ordering::Relaxed);

        for i in 0..NUM_STRIPS {
            let s = &st.strips[i];
            strip_proc_l[i].copy_from_slice(&strip_raw_l[i]);
            strip_proc_r[i].copy_from_slice(&strip_raw_r[i]);

            let effective_mute = s.mute || (any_solo && !s.solo) || (i == 0 && cough_active);
            let strip_duck = if s.duck_enable { duck_lin } else { 1.0 };

            let (mut pk_l, mut pk_r) = strip_dsps[i].process_block(
                &mut strip_proc_l[i],
                &mut strip_proc_r[i],
                s.hpf_hz,
                s.eq_low,
                s.eq_mid,
                s.eq_high,
                s.pan_x,
                s.pan_y,
                s.intellipan_mode,
                s.is_virtual,
                s.compressor,
                s.gate,
                s.denoiser,
                s.rnnoise_enabled,
                s.rnnoise_mix,
                s.deesser,
                s.warmth,
                s.bypass_fx,
                s.gain_db,
                strip_duck,
                s.limiter_db,
                s.mono,
                s.mute_center,
                s.phase_invert,
                s.stereo_width,
                effective_mute,
            );

            // =========================================================================
            // AI per-strip chain (runs after classic DSP; bypassed during A/B comparison)
            // =========================================================================
            let mut ai_modified = false;
            if !s.bypass_fx {
                let s_ai = &st.strips[i].ai;
                let chain = &mut strip_ai[i];

                let need_classify = s_ai.enabled[AiFunction::SpeechMusicDetection as usize]
                    || s_ai.enabled[AiFunction::AutoMix as usize]
                    || s_ai.enabled[AiFunction::AdvancedNoiseSuppression as usize];

                let class = if need_classify {
                    let c = chain
                        .speech_music
                        .classify(&strip_proc_l[i], &strip_proc_r[i]);
                    tel_strip_ai_class[i] = c.class.as_u8();
                    c
                } else {
                    tel_strip_ai_class[i] = 0;
                    Classification::default()
                };

                // 1. Stem separation: remix vocals/drums/bass/other with user gains
                if s_ai.enabled[AiFunction::StemSeparation as usize] {
                    let gains = StemGains {
                        vocals: s_ai.stem_vocal_gain,
                        drums: s_ai.stem_drums_gain,
                        bass: s_ai.stem_bass_gain,
                        other: s_ai.stem_other_gain,
                    };
                    chain
                        .stem
                        .process(&mut strip_proc_l[i], &mut strip_proc_r[i], &gains);
                    ai_modified = true;
                }

                // 2. Advanced noise suppression (beyond RNNoise)
                if s_ai.enabled[AiFunction::AdvancedNoiseSuppression as usize] {
                    chain.noise_sup.set_vad(class.speech_confidence.max(strip_dsps[i].last_vad));
                    chain.noise_sup.set_strength(s_ai.adv_noise_strength);
                    chain.noise_sup.process_block(
                        &mut strip_proc_l[i],
                        &mut strip_proc_r[i],
                        s_ai.adv_noise_strength,
                    );
                    ai_modified = true;
                }

                // 3. Acoustic Echo Cancellation (reference = previous master monitor output)
                if s_ai.enabled[AiFunction::AcousticEchoCancellation as usize] {
                    chain.aec.set_enabled(true);
                    chain.aec.set_depth(s_ai.aec_depth_db);
                    let _ = chain.aec.process_block(
                        &mut strip_proc_l[i],
                        &mut strip_proc_r[i],
                        &master_l,
                        &master_r,
                    );
                    ai_modified = true;
                }

                // 4. Automatic EQ: analyze spectral balance + apply corrective curve
                if s_ai.enabled[AiFunction::AutoEq as usize] {
                    chain.auto_eq.set_strength(s_ai.auto_eq_strength);
                    let curve = chain
                        .auto_eq
                        .analyze(&strip_proc_l[i], &strip_proc_r[i]);
                    chain
                        .auto_eq
                        .apply(&mut strip_proc_l[i], &mut strip_proc_r[i], &curve);
                    ai_modified = true;
                }

                // 5. Loudness normalization: measure LUFS + ride gain to target
                if s_ai.enabled[AiFunction::LoudnessNormalization as usize] {
                    chain
                        .loudness
                        .set_target(s_ai.loudness_target_lufs);
                    let (mom_lufs, _, gain) = chain
                        .loudness
                        .process_block(&strip_proc_l[i], &strip_proc_r[i]);
                    tel_strip_ai_lufs[i] = mom_lufs;
                    for k in 0..strip_proc_l[i].len() {
                        strip_proc_l[i][k] *= gain;
                        strip_proc_r[i][k] *= gain;
                    }
                    ai_modified = true;
                } else {
                    tel_strip_ai_lufs[i] = -70.0;
                }

                // 6. Intelligent auto-mix: ride strip gain toward target level
                if s_ai.enabled[AiFunction::AutoMix as usize] {
                    let target_db = if s_ai.enabled[AiFunction::SpeechMusicDetection as usize] {
                        class.suggested_target_db()
                    } else {
                        s_ai.auto_mix_target_db
                    };
                    // Measure current block RMS for stable level tracking
                    let mut sum_sq = 0.0_f32;
                    for k in 0..BLOCK_SIZE {
                        let m = (strip_proc_l[i][k] + strip_proc_r[i][k]) * 0.5;
                        sum_sq += m * m;
                    }
                    let rms_db = lin_to_db((sum_sq / BLOCK_SIZE as f32).sqrt().max(1e-6));
                    let mix_gain = chain.auto_mix.ride_strip(i, rms_db, target_db);
                    for k in 0..strip_proc_l[i].len() {
                        strip_proc_l[i][k] *= mix_gain;
                        strip_proc_r[i][k] *= mix_gain;
                    }
                    ai_modified = true;
                }
            }

            // Re-peak after AI gain staging for accurate telemetry
            if ai_modified {
                pk_l = 0.0;
                pk_r = 0.0;
                for k in 0..BLOCK_SIZE {
                    pk_l = pk_l.max(strip_proc_l[i][k].abs());
                    pk_r = pk_r.max(strip_proc_r[i][k].abs());
                }
            }

            // Per-strip Audio Sync Delay (0..300 ms lip-sync alignment)
            strip_sync_delays[i].process_block(&mut strip_proc_l[i], &mut strip_proc_r[i], s.sync_delay_ms);

            tel_strip_l[i] = tel_strip_l[i].max(pk_l);
            tel_strip_r[i] = tel_strip_r[i].max(pk_r);
            tel_strip_gr[i] = tel_strip_gr[i].max(strip_dsps[i].last_gr_db);
            tel_strip_vad[i] = strip_dsps[i].last_vad;

            // Accumulate FX Sends
            if !effective_mute {
                if s.reverb_send > 0.05 && st.fx.reverb.enabled {
                    let send = (s.reverb_send / 10.0).powf(1.5);
                    for k in 0..BLOCK_SIZE {
                        rev_in_l[k] += strip_proc_l[i][k] * send;
                        rev_in_r[k] += strip_proc_r[i][k] * send;
                    }
                }
                if s.delay_send > 0.05 && st.fx.delay.enabled {
                    let send = (s.delay_send / 10.0).powf(1.5);
                    for k in 0..BLOCK_SIZE {
                        del_in_l[k] += strip_proc_l[i][k] * send;
                        del_in_r[k] += strip_proc_r[i][k] * send;
                    }
                }
            }
        }

        // 4. Process Global Reverb & Stereo Delay Send FX
        if st.fx.reverb.enabled {
            reverb.process_block(
                &rev_in_l,
                &rev_in_r,
                &mut rev_out_l,
                &mut rev_out_r,
                st.fx.reverb.room_size,
                st.fx.reverb.damping,
                st.fx.reverb.width,
                st.fx.reverb.pre_delay_ms,
                st.fx.reverb.wet_db,
            );
        } else {
            rev_out_l.fill(0.0);
            rev_out_r.fill(0.0);
        }

        if st.fx.delay.enabled {
            delay.process_block(
                &del_in_l,
                &del_in_r,
                &mut del_out_l,
                &mut del_out_r,
                st.fx.delay.time_ms,
                st.fx.delay.feedback,
                st.fx.delay.high_cut_hz,
                st.fx.delay.ping_pong,
                st.fx.delay.wet_db,
            );
        } else {
            del_out_l.fill(0.0);
            del_out_r.fill(0.0);
        }

        // 5. Route 8 Strips -> 8 Buses (A1..A5, B1..B3) with Sends-on-Fader & Pre/Post
        for b in 0..NUM_BUSES {
            bus_l[b].fill(0.0);
            bus_r[b].fill(0.0);
        }

        let primary_hw_bus = (0..5)
            .find(|&b| st.buses[b].device_name.is_some() && !st.buses[b].mute)
            .unwrap_or(0);

        for i in 0..NUM_STRIPS {
            let s = &st.strips[i];
            let effective_mute = s.mute || (any_solo && !s.solo) || (i == 0 && cough_active);
            if effective_mute && !s.pre_fader {
                continue;
            }
            let src_l = if s.pre_fader { &strip_raw_l[i] } else { &strip_proc_l[i] };
            let src_r = if s.pre_fader { &strip_raw_r[i] } else { &strip_proc_r[i] };

            for b in 0..NUM_BUSES {
                // Include Hardware Mic (strip 0) in Hardware Outputs A1..A5 when Master "+ MIC NA SAÍDA"
                // or 1-click "Ouvir Minha Voz (Teste)" is ON
                let force_mic_hw = i == 0
                    && b < 5
                    && ((st.master.include_mic_in_master && st.buses[b].device_name.is_some())
                        || (st.master.mic_monitor_test && b == primary_hw_bus));
                if s.routes[b] || force_mic_hw {
                    let send_trim = db_to_lin(s.bus_sends_db[b]);
                    if send_trim > 0.0001 {
                        for k in 0..BLOCK_SIZE {
                            bus_l[b][k] += src_l[k] * send_trim;
                            bus_r[b][k] += src_r[k] * send_trim;
                        }
                    }
                }
            }
        }

        // 6. Mix Tape Deck, Test Tone Generator, and Polyphonic Soundpad
        let (deck_playing, deck_pos, deck_dur) = {
            let mut d = deck.lock();
            d.looping = st.deck.looping;
            let pk = d.render_deck_block(
                &mut deck_l,
                &mut deck_r,
                db_to_lin(st.deck.gain_db),
                st.deck.test_tone,
            );
            tel_deck_peak = tel_deck_peak.max(pk);

            for b in 0..NUM_BUSES {
                if st.deck.routes[b] {
                    for k in 0..BLOCK_SIZE {
                        bus_l[b][k] += deck_l[k];
                        bus_r[b][k] += deck_r[k];
                    }
                }
            }

            d.mix_soundpad_into_buses(&mut bus_l, &mut bus_r);
            (d.playing, d.position_sec(), d.duration_sec())
        };

        // 7. Mix FX Returns + Process Per-Bus DSP + Dedicated MASTER Output Stage
        let master_target_g = if st.master.mute {
            0.0
        } else {
            let dim_db = if st.master.dim { -20.0 } else { 0.0 };
            db_to_lin(st.master.gain_db + dim_db)
        };
        let bal = st.master.balance.clamp(-1.0, 1.0);
        let master_bal_l = if bal <= 0.0 { 1.0 } else { (1.0 - bal).sqrt() };
        let master_bal_r = if bal >= 0.0 { 1.0 } else { (1.0 + bal).sqrt() };

        // Advance smooth master gain curve once per block into a local buffer
        let mut master_g_curve = [1.0_f32; BLOCK_SIZE];
        for k in 0..BLOCK_SIZE {
            master_smooth_gain += (master_target_g - master_smooth_gain) * 0.025;
            master_g_curve[k] = master_smooth_gain;
        }

        for b in 0..NUM_BUSES {
            let bus = &st.buses[b];
            let r_ret = bus.reverb_return;
            let d_ret = bus.delay_return;
            if r_ret > 0.001 || d_ret > 0.001 {
                for k in 0..BLOCK_SIZE {
                    bus_l[b][k] += rev_out_l[k] * r_ret + del_out_l[k] * d_ret;
                    bus_r[b][k] += rev_out_r[k] * r_ret + del_out_r[k] * d_ret;
                }
            }

            apply_bus_mode(&mut bus_l[b], &mut bus_r[b], bus.mode, bus.mono);

            if bus.eq_enabled {
                bus_eqs[b].process_block(&mut bus_l[b], &mut bus_r[b], &bus.eq_bands);
            }

            let apply_master = b < 5 || st.master.link_virtual_buses;
            let target_g = if bus.mute { 0.0 } else { db_to_lin(bus.gain_db) };
            let mut pk_l = 0.0_f32;
            let mut pk_r = 0.0_f32;
            let mut clipped = false;

            // Apply per-bus & Master gain/balance/mono before Master AI Mastering & Limiter
            for k in 0..BLOCK_SIZE {
                bus_smooth_gain[b] += (target_g - bus_smooth_gain[b]) * 0.02;
                let mut l = bus_l[b][k] * bus_smooth_gain[b];
                let mut r = bus_r[b][k] * bus_smooth_gain[b];

                if apply_master {
                    let mg = master_g_curve[k];
                    l *= mg * master_bal_l;
                    r *= mg * master_bal_r;
                    if st.master.mono {
                        let m = (l + r) * 0.5;
                        l = m;
                        r = m;
                    }
                }
                bus_l[b][k] = l;
                bus_r[b][k] = r;
            }

            // Master AI Stage (Loudness Normalization & AI Mastering) — skipped when Master A/B bypass is ON
            if apply_master
                && !st.master.bypass_fx
                && !bus.mute
                && !st.master.mute
                && (bus.device_name.is_some() || b == 0)
            {
                let m_ai = &st.master.ai;
                let master_loud_on = m_ai.enabled[AiFunction::LoudnessNormalization as usize];
                let master_ai_on = m_ai.enabled[AiFunction::AiMastering as usize];

                if master_loud_on && !master_ai_on {
                    bus_master_loudness[b].set_target(m_ai.loudness_target_lufs);
                    let (mom_lufs, _, gain) =
                        bus_master_loudness[b].process_block(&bus_l[b], &bus_r[b]);
                    for k in 0..BLOCK_SIZE {
                        bus_l[b][k] *= gain;
                        bus_r[b][k] *= gain;
                    }
                    if b == primary_hw_bus || b == 0 {
                        tel_master_ai_lufs = mom_lufs;
                        tel_master_ai_gain_db = lin_to_db(gain);
                    }
                } else if master_ai_on {
                    bus_master_ai[b].set_preset(m_ai.mastering_preset);
                    bus_master_ai[b].set_strength(m_ai.mastering_strength);
                    let (mom_lufs, _, out_gain_db) =
                        bus_master_ai[b].process_block(&mut bus_l[b], &mut bus_r[b]);
                    if b == primary_hw_bus || b == 0 {
                        tel_master_ai_lufs = mom_lufs;
                        tel_master_ai_gain_db = out_gain_db;
                    }
                } else if b == 0 {
                    tel_master_ai_lufs = -70.0;
                    tel_master_ai_gain_db = 0.0;
                }
            }

            // Master Spatial & Psychoacoustic Stage (Bass Enhancer + SRS WOW HD + Atmos 3D Virtualizer)
            if apply_master
                && !st.master.bypass_fx
                && !bus.mute
                && !st.master.mute
                && (bus.device_name.is_some() || b == 0)
            {
                bus_spatial[b].process_block(
                    &mut bus_l[b],
                    &mut bus_r[b],
                    st.master.bass_enhancer,
                    st.master.srs_wow,
                    st.master.atmos_mode,
                    st.master.atmos_depth,
                    st.master.surround_71_enabled,
                    st.master.surround_71_room,
                );
            }

            // Per-Bus Audio Sync Delay (0..300 ms lip-sync alignment)
            bus_sync_delays[b].process_block(&mut bus_l[b], &mut bus_r[b], bus.sync_delay_ms);

            // True-Peak Lookahead Brickwall Limiter (1.33 ms) & Peak Metering
            if bus.limiter_enabled || (apply_master && st.master.limiter_enabled) {
                let ceil = if apply_master {
                    st.master.limiter_ceiling_db
                } else {
                    -0.5
                };
                let (lp, rp, lim_hit) =
                    bus_limiters[b].process_block(&mut bus_l[b], &mut bus_r[b], ceil);
                pk_l = lp;
                pk_r = rp;
                clipped = lim_hit;
                if apply_master && (b == primary_hw_bus || b == 0) {
                    tel_master_limiter_gr = tel_master_limiter_gr.max(bus_limiters[b].last_gr_db);
                }
            } else {
                for k in 0..BLOCK_SIZE {
                    let l = bus_l[b][k];
                    let r = bus_r[b][k];
                    if l.abs() > 0.99 || r.abs() > 0.99 {
                        clipped = true;
                    }
                    pk_l = pk_l.max(l.abs());
                    pk_r = pk_r.max(r.abs());
                }
            }

            tel_bus_l[b] = tel_bus_l[b].max(pk_l);
            tel_bus_r[b] = tel_bus_r[b].max(pk_r);
            tel_bus_clip[b] |= clipped;
        }

        // Compute Dedicated Master Output Monitor Signal (primary A1 + any other active HW outputs)
        master_l.fill(0.0);
        master_r.fill(0.0);
        let mut active_hw_count = 0usize;
        for b in 0..5 {
            if st.buses[b].device_name.is_some() && !st.buses[b].mute {
                active_hw_count += 1;
            }
        }
        if active_hw_count <= 1 {
            // Monitor primary active hardware output (or A1 if none assigned)
            let primary = (0..5)
                .find(|&b| st.buses[b].device_name.is_some() && !st.buses[b].mute)
                .unwrap_or(0);
            master_l.copy_from_slice(&bus_l[primary]);
            master_r.copy_from_slice(&bus_r[primary]);
        } else {
            let norm = 1.0 / (active_hw_count as f32).sqrt();
            for b in 0..5 {
                if st.buses[b].device_name.is_some() && !st.buses[b].mute {
                    for k in 0..BLOCK_SIZE {
                        master_l[k] += bus_l[b][k] * norm;
                        master_r[k] += bus_r[b][k] * norm;
                    }
                }
            }
        }
        for k in 0..BLOCK_SIZE {
            let al = master_l[k].abs();
            let ar = master_r[k].abs();
            tel_master_l = tel_master_l.max(al);
            tel_master_r = tel_master_r.max(ar);
            if al > 0.98 || ar > 0.98 {
                tel_master_clip = true;
            }
        }

        // If "MASTER → OBS (B2)" is enabled, feed full Master Output (+ Mic if routed to B2 and not already in Master)
        // directly into B2 (EasySound Mic B2 — OBS Studio Mix) without double-summing!
        if st.master.send_master_to_obs && !st.buses[6].mute {
            let b2_gain = db_to_lin(st.buses[6].gain_db);
            let mic_already_in_master = st.master.include_mic_in_master || st.strips[0].routes[0];
            let mic_active_for_obs = !st.strips[0].mute && (!any_solo || st.strips[0].solo) && (st.strips[0].routes[6] || st.strips[0].routes[5]);
            let mut b2_pk_l = 0.0_f32;
            let mut b2_pk_r = 0.0_f32;
            for k in 0..BLOCK_SIZE {
                let mut l = master_l[k];
                let mut r = master_r[k];
                if !mic_already_in_master && mic_active_for_obs {
                    let trim = db_to_lin(st.strips[0].bus_sends_db[6]);
                    l += strip_proc_l[0][k] * trim;
                    r += strip_proc_r[0][k] * trim;
                }
                l *= b2_gain;
                r *= b2_gain;
                if st.buses[6].limiter_enabled {
                    if l.abs() > 0.96 { l = 0.96 * (l / 0.96).tanh(); }
                    if r.abs() > 0.96 { r = 0.96 * (r / 0.96).tanh(); }
                }
                bus_l[6][k] = l;
                bus_r[6][k] = r;
                b2_pk_l = b2_pk_l.max(l.abs());
                b2_pk_r = b2_pk_r.max(r.abs());
            }
            tel_bus_l[6] = tel_bus_l[6].max(b2_pk_l);
            tel_bus_r[6] = tel_bus_r[6].max(b2_pk_r);
        }

        // 8. Feed Monitor Bus (or MASTER when monitor_bus == 8) to Live FFT + LUFS
        if st.monitor_bus >= NUM_BUSES {
            analyzer.push_block(&master_l, &master_r);
        } else {
            analyzer.push_block(&bus_l[st.monitor_bus], &bus_r[st.monitor_bus]);
        }

        // 9. Feed Recorder Bus (or MASTER when source_bus == 8) to WAV Recorder
        let (is_recording, recording_sec, recording_file) = {
            let mut rec = recorder.lock();
            if rec.is_recording() {
                if st.recorder.source_bus >= NUM_BUSES {
                    rec.push_block(&master_l, &master_r);
                } else {
                    rec.push_block(&bus_l[st.recorder.source_bus], &bus_r[st.recorder.source_bus]);
                }
            }
            (rec.is_recording(), rec.duration_sec(), rec.active_file.clone())
        };

        // 10. Push all 8 Buses into their Output Playback Ring Buffers
        {
            let mut out_slots = outputs.lock();
            for b in 0..NUM_BUSES {
                if let Some(prod) = &mut out_slots[b].producer {
                    if prod.slots() >= BLOCK_SIZE * 2 {
                        for k in 0..BLOCK_SIZE {
                            interleaved[k * 2] = bus_l[b][k];
                            interleaved[k * 2 + 1] = bus_r[b][k];
                        }
                        if let Ok(chunk) = prod.write_chunk_uninit(BLOCK_SIZE * 2) {
                            chunk.fill_from_iter(interleaved.iter().copied());
                        }
                    }
                }
            }
        }

        // Measure DSP CPU load %
        let elapsed = loop_start.elapsed().as_secs_f32();
        let budget = block_dur.as_secs_f32();
        let load = (elapsed / budget * 100.0).clamp(0.0, 100.0);
        cpu_ema = cpu_ema * 0.92 + load * 0.08;

        // 11. Emit Telemetry at ~30 Hz (every 6 audio blocks = 32ms)
        block_counter += 1;
        if block_counter >= 6 {
            block_counter = 0;
            let (spectrum, lufs) = analyzer.compute();
            let telemetry = AudioTelemetry {
                strip_peaks_l: tel_strip_l,
                strip_peaks_r: tel_strip_r,
                strip_gr_db: tel_strip_gr,
                strip_vad: tel_strip_vad,
                bus_peaks_l: tel_bus_l,
                bus_peaks_r: tel_bus_r,
                bus_clip: tel_bus_clip,
                master_peak_l: tel_master_l,
                master_peak_r: tel_master_r,
                master_clip: tel_master_clip,
                deck_peak: tel_deck_peak,
                deck_playing,
                deck_position_sec: deck_pos,
                deck_duration_sec: deck_dur,
                is_recording,
                recording_sec,
                recording_file,
                ducker_gr_db: duck_gr_db,
                monitor_lufs: lufs,
                spectrum,
                cpu_load_pct: cpu_ema,
                sample_rate: ENGINE_SAMPLE_RATE,
                block_size: BLOCK_SIZE,
                engine_running: true,
                strip_ai_class: tel_strip_ai_class,
                strip_ai_lufs: tel_strip_ai_lufs,
                master_ai_lufs: tel_master_ai_lufs,
                master_ai_gain_db: tel_master_ai_gain_db,
                master_limiter_gr_db: tel_master_limiter_gr,
                cough_mute_active: cough_active,
                calibrating_strip: cal_strip_id,
                calibration_progress: cal_progress,
            };
            let _ = app_handle.emit("audio-telemetry", &telemetry);

            tel_strip_l = [0.0; NUM_STRIPS];
            tel_strip_r = [0.0; NUM_STRIPS];
            tel_strip_gr = [0.0; NUM_STRIPS];
            tel_strip_vad = [0.0; NUM_STRIPS];
            tel_bus_l = [0.0; NUM_BUSES];
            tel_bus_r = [0.0; NUM_BUSES];
            tel_bus_clip = [false; NUM_BUSES];
            tel_master_l = 0.0;
            tel_master_r = 0.0;
            tel_master_clip = false;
            tel_master_limiter_gr = 0.0;
            tel_deck_peak = 0.0;
        }

        // Clean drift-compensated pacing without busy-spinning CPU
        next_tick += block_dur;
        let now = Instant::now();
        if next_tick > now {
            thread::sleep(next_tick - now);
        } else if now.duration_since(next_tick) > Duration::from_millis(25) {
            next_tick = now;
        }
    }
}
