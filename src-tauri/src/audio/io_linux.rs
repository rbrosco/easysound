use std::fs::OpenOptions;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use libpulse_binding::def::BufferAttr;
use libpulse_binding::sample::{Format, Spec};
use libpulse_binding::stream::Direction;
use libpulse_simple_binding::Simple;
use rtrb::{Consumer, Producer};

use crate::audio::deck::ENGINE_SAMPLE_RATE;
use crate::audio::engine::BLOCK_SIZE;
use crate::audio::pulse_ctl::virtual_mic_pipe_path;

pub fn capture_worker(
    device: String,
    stream_name: String,
    mut producer: Producer<f32>,
    stop: Arc<AtomicBool>,
) {
    let spec = Spec {
        format: Format::FLOAT32NE,
        channels: 2,
        rate: ENGINE_SAMPLE_RATE,
    };
    let frag_bytes = (BLOCK_SIZE * 2 * std::mem::size_of::<f32>()) as u32;
    let attr = BufferAttr {
        maxlength: frag_bytes * 12,
        tlength: u32::MAX,
        prebuf: u32::MAX,
        minreq: u32::MAX,
        fragsize: frag_bytes,
    };

    let mut raw_buf = vec![0u8; frag_bytes as usize];
    let mut f32_buf = vec![0.0f32; BLOCK_SIZE * 2];

    while !stop.load(Ordering::Relaxed) {
        let simple = match Simple::new(
            None,
            "EasySound Pro",
            Direction::Record,
            Some(&device),
            &stream_name,
            &spec,
            None,
            Some(&attr),
        ) {
            Ok(s) => s,
            Err(e) => {
                log::warn!("Capture open failed for {}: {:?}", device, e);
                thread::sleep(Duration::from_millis(600));
                continue;
            }
        };

        while !stop.load(Ordering::Relaxed) {
            if simple.read(&mut raw_buf).is_err() {
                break;
            }
            for (i, chunk) in raw_buf.chunks_exact(4).enumerate() {
                f32_buf[i] = f32::from_ne_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
            }
            let slots = producer.slots();
            if slots >= f32_buf.len() {
                if let Ok(chunk) = producer.write_chunk_uninit(f32_buf.len()) {
                    chunk.fill_from_iter(f32_buf.iter().copied());
                }
            }
        }
    }
}

pub fn playback_worker(
    device: String,
    stream_name: String,
    mut consumer: Consumer<f32>,
    stop: Arc<AtomicBool>,
) {
    let spec = Spec {
        format: Format::FLOAT32NE,
        channels: 2,
        rate: ENGINE_SAMPLE_RATE,
    };
    let block_bytes = (BLOCK_SIZE * 2 * std::mem::size_of::<f32>()) as u32;
    let attr = BufferAttr {
        maxlength: block_bytes * 8,
        tlength: block_bytes * 3,
        prebuf: block_bytes * 2,
        minreq: block_bytes,
        fragsize: u32::MAX,
    };

    let mut raw_buf = vec![0u8; block_bytes as usize];
    let mut f32_buf = vec![0.0f32; BLOCK_SIZE * 2];

    while !stop.load(Ordering::Relaxed) {
        let simple = match Simple::new(
            None,
            "EasySound Pro",
            Direction::Playback,
            Some(&device),
            &stream_name,
            &spec,
            None,
            Some(&attr),
        ) {
            Ok(s) => s,
            Err(e) => {
                log::warn!("Playback open failed for {}: {:?}", device, e);
                thread::sleep(Duration::from_millis(600));
                continue;
            }
        };

        while !stop.load(Ordering::Relaxed) {
            let avail = consumer.slots();
            if avail > BLOCK_SIZE * 2 * 6 {
                let to_drop = ((avail - BLOCK_SIZE * 2 * 2) / 2) * 2;
                if let Ok(chunk) = consumer.read_chunk(to_drop) {
                    chunk.commit_all();
                }
            }

            let mut waited = 0u32;
            while consumer.slots() < f32_buf.len() && waited < 16 && !stop.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_micros(500));
                waited += 1;
            }

            if consumer.slots() >= f32_buf.len() {
                if let Ok(chunk) = consumer.read_chunk(f32_buf.len()) {
                    let (s1, s2) = chunk.as_slices();
                    let n1 = s1.len();
                    f32_buf[..n1].copy_from_slice(s1);
                    if !s2.is_empty() {
                        f32_buf[n1..].copy_from_slice(s2);
                    }
                    chunk.commit_all();
                }
            } else {
                f32_buf.fill(0.0);
            }

            for (i, &sample) in f32_buf.iter().enumerate() {
                let bytes = sample.clamp(-1.0, 1.0).to_ne_bytes();
                let o = i * 4;
                raw_buf[o] = bytes[0];
                raw_buf[o + 1] = bytes[1];
                raw_buf[o + 2] = bytes[2];
                raw_buf[o + 3] = bytes[3];
            }

            if simple.write(&raw_buf).is_err() {
                break;
            }
        }
    }
}

/// Non-blocking FIFO writer feeding pure PipeWire Virtual Microphones (B1, B2, B3)
pub fn pipe_playback_worker(tag: String, mut consumer: Consumer<f32>, stop: Arc<AtomicBool>) {
    let pipe_path = virtual_mic_pipe_path(&tag);
    let block_bytes = BLOCK_SIZE * 2 * std::mem::size_of::<f32>();
    let mut raw_buf = vec![0u8; block_bytes];
    let mut f32_buf = vec![0.0f32; BLOCK_SIZE * 2];

    while !stop.load(Ordering::Relaxed) {
        let mut file = match OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(&pipe_path)
        {
            Ok(f) => f,
            Err(_) => {
                thread::sleep(Duration::from_millis(120));
                continue;
            }
        };

        while !stop.load(Ordering::Relaxed) {
            let avail = consumer.slots();
            if avail > BLOCK_SIZE * 2 * 6 {
                let to_drop = ((avail - BLOCK_SIZE * 2 * 2) / 2) * 2;
                if let Ok(chunk) = consumer.read_chunk(to_drop) {
                    chunk.commit_all();
                }
            }

            if consumer.slots() < f32_buf.len() {
                thread::sleep(Duration::from_millis(2));
                continue;
            }

            if let Ok(chunk) = consumer.read_chunk(f32_buf.len()) {
                let (s1, s2) = chunk.as_slices();
                let n1 = s1.len();
                f32_buf[..n1].copy_from_slice(s1);
                if !s2.is_empty() {
                    f32_buf[n1..].copy_from_slice(s2);
                }
                chunk.commit_all();
            }

            for (i, &sample) in f32_buf.iter().enumerate() {
                let bytes = sample.clamp(-1.0, 1.0).to_ne_bytes();
                let o = i * 4;
                raw_buf[o] = bytes[0];
                raw_buf[o + 1] = bytes[1];
                raw_buf[o + 2] = bytes[2];
                raw_buf[o + 3] = bytes[3];
            }

            match file.write(&raw_buf) {
                Ok(_) => {}
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(_) => {
                    thread::sleep(Duration::from_millis(100));
                    break;
                }
            }
        }
    }
}
