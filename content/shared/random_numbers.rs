/// Returns numbers from 0 to limit - 1 that look random, but are always the same.
fn random_numbers(count: usize, limit: usize, mut seed: u64) -> Vec<usize> {
    let mut next = || {
        seed = (seed * 1103515245 + 12345) & 0x7FFF_FFFF;
        (seed >> 12) as usize % limit
    };
    (0..count).map(|_| next()).collect()
}
