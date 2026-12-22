use std::f32::consts::TAU;

pub(crate) fn create_sine_table(sample_rate: u64, amplitude: f32) -> Vec<f32> {
    let period = (sample_rate / 1_000) as usize;
    (0..period)
        .map(|t| {
            let phase = TAU * 1_000.0f32 * (t as f32) / (sample_rate as f32);
            amplitude * phase.sin()
        })
        .collect()
}
