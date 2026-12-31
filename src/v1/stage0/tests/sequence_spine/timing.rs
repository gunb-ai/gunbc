use std::time::Instant;

pub(super) fn median(mut run: impl FnMut()) -> u128 {
    run();
    let mut samples = [0; 9];
    for time in &mut samples {
        let start = Instant::now();
        run();
        *time = start.elapsed().as_nanos();
    }
    samples.sort_unstable();
    samples[4]
}
