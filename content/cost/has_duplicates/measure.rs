fn with_largest(count: usize) -> std::time::Duration {
    let numbers: Vec<i64> = (0..count as i64).collect();
    time_of(|| largest(std::hint::black_box(&numbers)))
}

fn with_has_duplicates(count: usize) -> std::time::Duration {
    // All numbers are different, so that every pair has to be compared.
    let numbers: Vec<i64> = (0..count as i64).collect();
    time_of(|| has_duplicates(std::hint::black_box(&numbers)))
}

fn measure_all() {
    measure(
        "O(n²) and O(n)",
        "n",
        &[2000, 4000, 6000, 8000, 10000],
        &[
            ("has_duplicates", with_has_duplicates),
            ("largest", with_largest),
        ],
    );
}
