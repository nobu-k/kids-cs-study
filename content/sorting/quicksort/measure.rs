fn numbers_to_sort(count: usize) -> Vec<u64> {
    random_numbers(count).iter().map(|&n| n as u64).collect()
}

fn with_merge_sort(count: usize) -> std::time::Duration {
    let numbers = numbers_to_sort(count);
    time_of(|| merge_sort(&numbers))
}

fn with_quicksort(count: usize) -> std::time::Duration {
    let mut numbers = numbers_to_sort(count);
    time_of(|| quicksort(&mut numbers))
}

fn measure_all() {
    measure(
        "Sorting n numbers in a mixed order",
        "n",
        &[10000, 50000, 100000, 200000, 300000, 400000],
        &[
            ("quicksort", with_quicksort),
            ("merge sort", with_merge_sort),
        ],
    );
}
