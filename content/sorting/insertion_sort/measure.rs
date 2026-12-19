fn sort_mixed(count: usize) -> std::time::Duration {
    let mut numbers: Vec<u64> = random_numbers(count).iter().map(|&n| n as u64).collect();
    time_of(|| insertion_sort(&mut numbers))
}

fn sort_sorted(count: usize) -> std::time::Duration {
    let mut numbers: Vec<u64> = (0..count as u64).collect();
    time_of(|| insertion_sort(&mut numbers))
}

fn measure_all() {
    measure(
        "insertion_sort with n numbers",
        "n",
        &[2000, 5000, 10000, 15000, 20000],
        &[("mixed order", sort_mixed), ("already sorted", sort_sorted)],
    );
}
