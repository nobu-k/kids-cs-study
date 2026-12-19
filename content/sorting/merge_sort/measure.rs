fn numbers_to_sort(count: usize) -> Vec<u64> {
    random_numbers(count).iter().map(|&n| n as u64).collect()
}

fn with_insertion_sort(count: usize) -> std::time::Duration {
    let mut numbers = numbers_to_sort(count);
    time_of(|| insertion_sort(&mut numbers))
}

fn with_merge_sort(count: usize) -> std::time::Duration {
    let numbers = numbers_to_sort(count);
    time_of(|| merge_sort(&numbers))
}

fn measure_all() {
    measure(
        "Sorting n numbers in a mixed order",
        "n",
        &[1000, 2500, 5000, 10000, 15000, 20000],
        &[
            ("merge sort", with_merge_sort),
            ("insertion sort", with_insertion_sort),
        ],
    );
}
