fn ages(count: usize) -> Vec<u64> {
    random_numbers(count)
        .iter()
        .map(|&n| n as u64 % 100)
        .collect()
}

fn with_counting_sort(count: usize) -> std::time::Duration {
    let numbers = ages(count);
    time_of(|| counting_sort(&numbers, 100))
}

fn with_quicksort(count: usize) -> std::time::Duration {
    let mut numbers = ages(count);
    time_of(|| quicksort(&mut numbers))
}

fn measure_all() {
    measure(
        "Sorting n numbers below 100",
        "n",
        &[50000, 100000, 200000, 400000, 600000],
        &[
            ("counting sort", with_counting_sort),
            ("quicksort", with_quicksort),
        ],
    );
}
