fn with_largest(count: usize) -> std::time::Duration {
    let numbers = random_numbers(count);
    time_of(|| largest(std::hint::black_box(&numbers)))
}

fn measure_all() {
    measure(
        "Finding the largest of n numbers",
        "n",
        &[400_000, 800_000, 1_200_000, 1_600_000, 2_000_000],
        &[("largest", with_largest)],
    );
}
