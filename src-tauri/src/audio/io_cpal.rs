use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Sample, SampleFormat};
use rtrb::{Consumer, Producer};

use crate::audio::engine::BLOCK_SIZE;

fn find_input_device(name: &str) -> Option<cpal::Device> {
    let host = cpal::default_host();
    if let Ok(mut devs) = host.input_devices() {
        if let Some(d) = devs.find(|d| d.name().map(|n| n == name).unwrap_or(false)) {
            return Some(d);
        }
    }
    None
}

fn find_output_device(name: &str) -> Option<cpal::Device> {
    let host = cpal::default_host();
    if let Ok(mut devs) = host.output_devices() {
        if let Some(d) = devs.find(|d| d.name().map(|n| n == name).unwrap_or(false)) {
            return Some(d);
        }
    }
    None
}

pub fn capture_worker(
    device: String,
    _stream_name: String,
    producer: Producer<f32>,
    stop: Arc<AtomicBool>,
) {
    let mut prod_opt = Some(producer);
    while !stop.load(Ordering::Relaxed) {
        let Some(dev) = find_input_device(&device) else {
            thread::sleep(Duration::from_millis(600));
            continue;
        };
        let Ok(cfg) = dev.default_input_config() else {
            thread::sleep(Duration::from_millis(600));
            continue;
        };
        let Some(mut prod) = prod_opt.take() else {
            break;
        };
        let channels = cfg.channels() as usize;
        let sample_fmt = cfg.sample_format();
        let stream_cfg: cpal::StreamConfig = cfg.into();

        let err_fn = |err| log::warn!("WASAPI input stream error: {}", err);

        let stream_res = match sample_fmt {
            SampleFormat::F32 => dev.build_input_stream(
                &stream_cfg,
                move |data: &[f32], _| push_interleaved(&mut prod, data, channels),
                err_fn,
                None,
            ),
            SampleFormat::I16 => dev.build_input_stream(
                &stream_cfg,
                move |data: &[i16], _| {
                    let conv: Vec<f32> = data.iter().map(|&s| s.to_sample::<f32>()).collect();
                    push_interleaved(&mut prod, &conv, channels);
                },
                err_fn,
                None,
            ),
            SampleFormat::U16 => dev.build_input_stream(
                &stream_cfg,
                move |data: &[u16], _| {
                    let conv: Vec<f32> = data.iter().map(|&s| s.to_sample::<f32>()).collect();
                    push_interleaved(&mut prod, &conv, channels);
                },
                err_fn,
                None,
            ),
            _ => break,
        };

        let Ok(stream) = stream_res else {
            break;
        };
        if stream.play().is_err() {
            break;
        }
        while !stop.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(50));
        }
        drop(stream);
        break;
    }
}

fn push_interleaved(prod: &mut Producer<f32>, data: &[f32], channels: usize) {
    if channels == 0 {
        return;
    }
    let frames = data.len() / channels;
    let needed = frames * 2;
    if prod.slots() >= needed {
        if let Ok(chunk) = prod.write_chunk_uninit(needed) {
            chunk.fill_from_iter((0..frames).flat_map(|f| {
                let base = f * channels;
                let l = data[base];
                let r = if channels >= 2 { data[base + 1] } else { l };
                [l, r]
            }));
        }
    }
}

pub fn playback_worker(
    device: String,
    _stream_name: String,
    consumer: Consumer<f32>,
    stop: Arc<AtomicBool>,
) {
    let mut cons_opt = Some(consumer);
    while !stop.load(Ordering::Relaxed) {
        let Some(dev) = find_output_device(&device) else {
            thread::sleep(Duration::from_millis(600));
            continue;
        };
        let Ok(cfg) = dev.default_output_config() else {
            thread::sleep(Duration::from_millis(600));
            continue;
        };
        let Some(mut cons) = cons_opt.take() else {
            break;
        };
        let channels = cfg.channels() as usize;
        let sample_fmt = cfg.sample_format();
        let stream_cfg: cpal::StreamConfig = cfg.into();

        let err_fn = |err| log::warn!("WASAPI output stream error: {}", err);

        let stream_res = match sample_fmt {
            SampleFormat::F32 => dev.build_output_stream(
                &stream_cfg,
                move |out: &mut [f32], _| pull_interleaved(&mut cons, out, channels),
                err_fn,
                None,
            ),
            SampleFormat::I16 => dev.build_output_stream(
                &stream_cfg,
                move |out: &mut [i16], _| {
                    let mut tmp = vec![0.0_f32; out.len()];
                    pull_interleaved(&mut cons, &mut tmp, channels);
                    for (dst, &src) in out.iter_mut().zip(tmp.iter()) {
                        *dst = src.clamp(-1.0, 1.0).to_sample::<i16>();
                    }
                },
                err_fn,
                None,
            ),
            SampleFormat::U16 => dev.build_output_stream(
                &stream_cfg,
                move |out: &mut [u16], _| {
                    let mut tmp = vec![0.0_f32; out.len()];
                    pull_interleaved(&mut cons, &mut tmp, channels);
                    for (dst, &src) in out.iter_mut().zip(tmp.iter()) {
                        *dst = src.clamp(-1.0, 1.0).to_sample::<u16>();
                    }
                },
                err_fn,
                None,
            ),
            _ => break,
        };

        let Ok(stream) = stream_res else {
            break;
        };
        if stream.play().is_err() {
            break;
        }
        while !stop.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(50));
        }
        drop(stream);
        break;
    }
}

fn pull_interleaved(cons: &mut Consumer<f32>, out: &mut [f32], channels: usize) {
    if channels == 0 {
        out.fill(0.0);
        return;
    }
    let avail = cons.slots();
    if avail > BLOCK_SIZE * 2 * 8 {
        let drop_n = ((avail - BLOCK_SIZE * 2 * 2) / 2) * 2;
        if let Ok(c) = cons.read_chunk(drop_n) {
            c.commit_all();
        }
    }
    let frames = out.len() / channels;
    let needed = frames * 2;
    if cons.slots() >= needed {
        if let Ok(chunk) = cons.read_chunk(needed) {
            let (s1, s2) = chunk.as_slices();
            for f in 0..frames {
                let il = f * 2;
                let ir = il + 1;
                let l = if il < s1.len() { s1[il] } else { s2[il - s1.len()] };
                let r = if ir < s1.len() { s1[ir] } else { s2[ir - s1.len()] };
                let base = f * channels;
                out[base] = l;
                if channels >= 2 {
                    out[base + 1] = r;
                }
                for ch in 2..channels {
                    out[base + ch] = 0.0;
                }
            }
            chunk.commit_all();
            return;
        }
    }
    out.fill(0.0);
}

/// On Windows, virtual output buses B1/B2/B3 route to VB-Cable / Virtual Audio Cable if installed
pub fn pipe_playback_worker(tag: String, mut consumer: Consumer<f32>, stop: Arc<AtomicBool>) {
    let host = cpal::default_host();
    let cable_name = host.output_devices().ok().and_then(|devs| {
        let cables: Vec<String> = devs
            .filter_map(|d| d.name().ok())
            .filter(|n| {
                let lo = n.to_lowercase();
                lo.contains("cable input") || lo.contains("virtual")
            })
            .collect();
        let idx = match tag.as_str() {
            "b1" => 0,
            "b2" => 1,
            _ => 2,
        };
        cables.get(idx).cloned()
    });

    if let Some(dev_name) = cable_name {
        playback_worker(dev_name, format!("EasySound {}", tag), consumer, stop);
    } else {
        // Drain ring buffer cleanly while no virtual cable driver is installed on Windows
        while !stop.load(Ordering::Relaxed) {
            let n = consumer.slots();
            if n > 0 {
                if let Ok(c) = consumer.read_chunk(n) {
                    c.commit_all();
                }
            }
            thread::sleep(Duration::from_millis(20));
        }
    }
}
