mod config;
mod util;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use clap::Parser;
use std::thread;
use std::time::Duration;
use mxl::config::get_mxl_so_path;
use log::{info, warn};

#[inline]
fn is_pip_active(sample_index: u64, sample_rate: u64, pip_minutes: u64) -> bool {
    let utc_seconds = (sample_index / sample_rate) - 37;

    let minute_in_hour = (utc_seconds / 60) % 60;
    let sec_in_minute = utc_seconds % 60;
    let sample_in_sec = sample_index % sample_rate;

    match sec_in_minute {
        55..=59 => (sample_in_sec < (sample_rate / 10)) && (minute_in_hour + 1) % pip_minutes == 0,
        0 => sample_in_sec < (sample_rate / 2) && minute_in_hour % pip_minutes == 0,
        _ => false,
    }
}

fn write_chunk(
    writer: &mxl::SamplesWriter,
    write_idx: u64,
    sample_rate: u64,
    channels: usize,
    chunk_size: usize,
    pip_minutes: u64,
    prewritten_sine_data: &[u8],
) -> Result<(), Box<dyn std::error::Error>> {
    let mut buffer_slice = writer.open_samples(write_idx, chunk_size)?;

    if is_pip_active(write_idx, sample_rate, pip_minutes) {
        for ch in 0..channels {
            let (dest, dest_wrapped) = buffer_slice.channel_data_mut(ch)?;

            let split = dest.len();
            let (src_first, src_wrapped) = prewritten_sine_data.split_at(split);

            dest.copy_from_slice(src_first);
            dest_wrapped.copy_from_slice(src_wrapped);
        }
    } else {
        for ch in 0..channels {
            let (dest, dest_wrapped) = buffer_slice.channel_data_mut(ch)?;
            dest.fill(0);
            dest_wrapped.fill(0);
        }
    };

    buffer_slice.commit()?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = config::Args::parse();

    if let Err(reason) = config::validate(
        args.sample_rate,
        args.channels,
        args.chunk_size,
        args.amplitude,
        args.minimum_chunks_ahead,
        args.pip_minutes,
    ) {
        eprintln!("Invalid args: {reason}");
        std::process::exit(2);
    }

    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .target(env_logger::Target::Stdout)
        .init();

    let running = Arc::new(AtomicBool::new(true));
    let r = Arc::clone(&running);
    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    })?;

    // Create bytes for pip chunks
    let sine_chunk: Vec<f32> = {
        let sine_table = util::create_sine_table(args.sample_rate, args.amplitude);
        (0..args.chunk_size).map(|i| sine_table[i % sine_table.len()]).collect()
    };
    let sine_chunk_bytes = bytemuck::cast_slice(&sine_chunk);

    let mxl_api = mxl::load_api(get_mxl_so_path())?;
    let mxl_instance = mxl::MxlInstance::new(mxl_api, &args.domain_path, "")?;

    let grain_rate = args.sample_rate / (args.chunk_size as u64);
    let version = {
        let time = mxl_instance.get_time();
        let seconds = time / 1_000_000_000;
        let nanos = time % 1_000_000_000;
        format!("{seconds}:{nanos}")
    };
    let flow_def = format!(
        r#"{{
            "id": "{}",
            "format": "urn:x-nmos:format:audio",
            "version": "{}",
            "label": "Greenwich Time Signal",
            "description": "Generated 32-bit float PTP-accurate Greenwich Time Signal",
            "media_type": "audio/float32",
            "sample_rate": {{ "numerator": {}, "denominator": 1 }},
            "channel_count": {},
            "grain_rate": {{ "numerator": {}, "denominator": 1 }},
            "bit_depth": 32,
            "tags": {{ "urn:x-nmos:tag:grouphint/v1.0": ["Greenwich Time Signal:Audio"] }}
        }}"#,
        args.flow_id, version, args.sample_rate, args.channels, grain_rate
    );

    let (writer, flow_config_info, was_created) = mxl_instance.create_flow_writer(&flow_def, None)?;
    if was_created {
        warn!("using existing flow");
    } else {
        info!("created flow {}", flow_config_info.common().id());
    }
    let samples_writer = writer.to_samples_writer()?;
    let rate = flow_config_info.common().sample_rate()?;
    let chunk_samples = args.chunk_size as u64;

    info!("starting work");
    let now_idx = mxl_instance.get_current_index(&rate);

    // Snap to the next aligned CHUNK_SIZE boundary
    let mut write_idx = ((now_idx / chunk_samples) + 1) * chunk_samples;

    // Write chunks to catch up with args.minimum_chunks_ahead
    for _ in 0..(args.minimum_chunks_ahead.ceil() as u64) {
        write_chunk(
            &samples_writer,
            write_idx,
            args.sample_rate,
            args.channels,
            args.chunk_size,
            args.pip_minutes,
            &sine_chunk_bytes,
        )?;
        write_idx += chunk_samples;
    }

    let minimum_samples_ahead = (args.minimum_chunks_ahead * (args.chunk_size as f64)).round() as u64;
    while running.load(Ordering::Relaxed) {
        let trigger_idx = write_idx - minimum_samples_ahead;

        while running.load(Ordering::Relaxed) {
            let current_idx = mxl_instance.get_current_index(&rate);
            if current_idx >= trigger_idx {
                break;
            }
            let sleep_ns = ((trigger_idx - current_idx) * 1_000_000_000) / args.sample_rate;
            if sleep_ns > 500_000 {
                thread::sleep(Duration::from_nanos(sleep_ns - 250_000));
            } else {
                std::hint::spin_loop();
            }
        }

        write_chunk(
            &samples_writer,
            write_idx,
            args.sample_rate,
            args.channels,
            args.chunk_size,
            args.pip_minutes,
            &sine_chunk_bytes,
        )?;
        write_idx += chunk_samples;
    }

    info!("shutting down...");

    Ok(())
}
