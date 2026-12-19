fn with_loop(n: usize) -> std::time::Duration {
    time_of(|| {
        let mut result = 0;
        for number in 1..=n as u128 {
            // Without black_box, the compiler would find the formula itself.
            result += std::hint::black_box(number);
        }
        result
    })
}

fn with_sum_up_to(n: usize) -> std::time::Duration {
    time_of(|| sum_up_to(std::hint::black_box(n as u128)))
}

fn measure_all() {
    measure(
        "O(n) and O(1)",
        "n",
        &[200_000, 400_000, 600_000, 800_000, 1_000_000],
        &[("loop", with_loop), ("sum_up_to", with_sum_up_to)],
    );
}
