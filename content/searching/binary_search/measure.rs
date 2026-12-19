/// Returns a sorted list with the even numbers up to 2 * count, and 1000 numbers to look for.
fn prepare(count: usize) -> (Vec<i64>, Vec<i64>) {
    let numbers = (0..count as i64).map(|i| 2 * i).collect();
    let wanted = random_numbers(1000);
    let wanted = wanted.iter().map(|number| number % (2 * count as i64));
    (numbers, wanted.collect())
}

fn with_binary_search(count: usize) -> std::time::Duration {
    let (numbers, wanted) = prepare(count);
    time_of(|| {
        wanted
            .iter()
            .filter_map(|&number| binary_search(&numbers, number))
            .sum::<usize>()
    })
}

fn with_linear_search(count: usize) -> std::time::Duration {
    let (numbers, wanted) = prepare(count);
    time_of(|| {
        wanted
            .iter()
            .filter_map(|&number| linear_search(&numbers, number))
            .sum::<usize>()
    })
}

fn measure_all() {
    measure(
        "Looking for 1000 of n numbers",
        "n",
        &[500, 1000, 2000, 4000, 8000],
        &[
            ("binary_search", with_binary_search),
            ("linear_search", with_linear_search),
        ],
    );
}
