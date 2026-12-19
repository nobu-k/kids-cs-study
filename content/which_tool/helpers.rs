//: include ../shared/check_fast.rs
/// Returns the numbers from 0 up to `count` - 1 in an order that looks random.
fn scrambled(count: u32) -> Vec<u32> {
    (0..u64::from(count))
        .map(|i| ((i * 7919 + 4242) % u64::from(count)) as u32)
        .collect()
}
