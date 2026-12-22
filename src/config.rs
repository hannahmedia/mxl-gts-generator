use clap::Parser;

const DEFAULT_DOMAIN_PATH: &str = "/dev/shm/mxl";
const DEFAULT_FLOW_ID: &str = "d9939faf-239a-438c-a18d-925fab608832";
const DEFAULT_SAMPLE_RATE: u64 = 48_000;
const DEFAULT_CHANNELS: usize = 2;
const DEFAULT_CHUNK_SIZE: usize = 480; // 10ms per chunk
const DEFAULT_AMPLITUDE: f32 = 0.12589255; // -18dBFS
const DEFAULT_MINIMUM_CHUNKS_AHEAD: f64 = 0.5; // write when 50% of current chunk remaining
const DEFAULT_PIP_MINUTES: u64 = 15; // Signal every 15 minutes

pub(crate) const fn validate(
    sample_rate: u64,
    channels: usize,
    chunk_size: usize,
    amplitude: f32,
    minimum_chunks_ahead: f64,
    pip_minutes: u64,
) -> Result<(), &'static str> {
    if sample_rate == 0 || sample_rate % 10 != 0 {
        return Err("sample_rate must be > 0 and multiple of 10");
    }
    if channels <= 0 {
        return Err("channels must be at least 1");
    }
    if chunk_size <= 0 {
        return Err("chunk_size must be at least 1");
    }

    let sine_period_samples = (sample_rate / 1000) as usize;
    if chunk_size % sine_period_samples != 0 {
        return Err("chunk_size must be an integer multiple of (sample_rate / 1000Hz)\n\
                    (an integer number of chunks must be able to )");
    }

    let small_pip_samples = (sample_rate / 10) as usize; // 100ms pip
    if small_pip_samples % chunk_size != 0 {
        return Err("chunk_size must be a factor of (sample_rate * 0.100s)\n\
                    (an integer number of chunks must be able to perfectly fit the 100ms pip)");
    }

    if amplitude < 0.0 || amplitude > 1.0 {
        return Err("amplitude must be in the range -inf dBFS to 0 dBFS");
    }
    if !(minimum_chunks_ahead >= 0.0 && minimum_chunks_ahead.is_finite()) {
        return Err("minimum_chunks_ahead must be a finite number >= 0.0");
    }

    if pip_minutes <= 0 || pip_minutes >= 60 {
        return Err("pip minutes must be between 1-59");
    }

    Ok(())
}

// Compile-time check for config
const _: () = {
    if let Err(msg) = validate(
        DEFAULT_SAMPLE_RATE,
        DEFAULT_CHANNELS,
        DEFAULT_CHUNK_SIZE,
        DEFAULT_AMPLITUDE,
        DEFAULT_MINIMUM_CHUNKS_AHEAD,
        DEFAULT_PIP_MINUTES,
    ) {
        panic!("{}", msg);
    }
};

fn convert_dbfs(s: &str) -> Result<f32, String> {
    let trimmed = s.trim();

    let val: f32 = trimmed
        .parse()
        .map_err(|_| format!("'{}' is not a valid dBFS value", s))?;

    if val.is_nan() || val == f32::INFINITY {
        return Err("dBFS cannot be NaN or +INF".to_string());
    }

    if val > 0.0f32 {
    	return Err("if you need amplitude >0dBFS, you'll have to modify the code; misconfiguration should not deafen you :)".to_string());
    }

    let linear_val = 10.0f32.powf(val / 20.0);

    Ok(linear_val)
}

#[derive(Parser, Debug)]
#[command(name = "mxl-pips-generator", about = "PTP-locked Greenwich Time Signal generator for EBU MXL")]
pub(crate) struct Args {
    /// Path to the MXL shared-memory domain directory
    #[arg(long, env, default_value = DEFAULT_DOMAIN_PATH)]
    pub(crate) domain_path: String,

    /// UUID for the generated NMOS audio flow
    #[arg(long, env, default_value = DEFAULT_FLOW_ID)]
    pub(crate) flow_id: String,

    /// Audio sample rate in Hz (must be divisible by 10 and tone_hz)
    #[arg(long, env, default_value_t = DEFAULT_SAMPLE_RATE)]
    pub(crate) sample_rate: u64,

    /// Number of planar audio channels
    #[arg(long, env, default_value_t = DEFAULT_CHANNELS)]
    pub(crate) channels: usize,

    /// Samples written per iteration (must be a multiple of sample_rate/tone_hz and divide sample_rate/10)
    #[arg(long, env, default_value_t = DEFAULT_CHUNK_SIZE)]
    pub(crate) chunk_size: usize,

    /// Amplitude in dBFS
    #[arg(long, env, default_value_t = DEFAULT_AMPLITUDE, allow_negative_numbers = true, value_parser = convert_dbfs)]
    pub(crate) amplitude: f32,

    /// Minimum number of chunks to keep pre-written ahead of the live PTP clock
    #[arg(long, env, default_value_t = DEFAULT_MINIMUM_CHUNKS_AHEAD)]
    pub(crate) minimum_chunks_ahead: f64,

    /// Minutes of the hour (multiples of) the signal should be active for
    #[arg(long, env, default_value_t = DEFAULT_PIP_MINUTES)]
    pub(crate) pip_minutes: u64,
}
