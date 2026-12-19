/// Returns `count` numbers below `limit` in a mixed order.
fn many_numbers(count: usize, limit: u64) -> Vec<u64> {
    let mut state: u64 = 12345;
    let mut next = || {
        state = (state * 1103515245 + 12345) % (1 << 31);
        state / 65536 % limit
    };
    (0..count).map(|_| next()).collect()
}
