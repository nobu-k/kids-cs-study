#[track_caller]
fn check(symbols: u128, guesses_per_second: u128, years: u128, expected: u32) {
    check_equal(
        &format!("safe_length({symbols}, {guesses_per_second}, {years})"),
        safe_length(symbols, guesses_per_second, years),
        expected,
    );
}

fn test_by_hand() {
    // One guess per second makes 31,536,000 guesses per year.
    check(10, 1, 1, 8);
}

fn test_one_symbol_is_enough() {
    check(40_000_000, 1, 1, 1);
}

fn test_small_letters() {
    check(26, 100_000_000_000, 100, 15);
}

fn test_all_symbols() {
    check(95, 100_000_000_000, 100, 11);
}

fn test_only_zeros_and_ones() {
    check(2, 100_000_000_000, 100, 69);
}

fn test_a_faster_attacker() {
    // 1,000 times as fast, but two or three letters more are enough.
    check(26, 100_000_000_000_000, 100, 17);
}

fn test_exactly_enough() {
    check(31_536_000, 1, 1, 1);
    check(31_536_000, 31_536_000, 1, 2);
}

fn main() {
    run_tests![
        test_by_hand,
        test_one_symbol_is_enough,
        test_small_letters,
        test_all_symbols,
        test_only_zeros_and_ones,
        test_a_faster_attacker,
        test_exactly_enough,
    ];
}
