/// 100 ranges, each with half of the numbers.
fn questions(count: usize) -> Vec<(usize, usize)> {
    (0..100)
        .map(|i| (i * count / 200, i * count / 200 + count / 2))
        .collect()
}

fn numbers_for(count: usize) -> Vec<i64> {
    random_numbers(count).into_iter().map(i64::from).collect()
}

fn with_adding_up(count: usize) -> std::time::Duration {
    let numbers = numbers_for(count);
    let questions = questions(count);
    time_of(|| {
        questions
            .iter()
            .map(|&(low, high)| numbers[low..high].iter().sum::<i64>())
            .collect::<Vec<_>>()
    })
}

fn with_range_sum(count: usize) -> std::time::Duration {
    let prefix = prefix_sums(&numbers_for(count));
    let questions = questions(count);
    time_of(|| {
        questions
            .iter()
            .map(|&(low, high)| range_sum(&prefix, low, high))
            .collect::<Vec<_>>()
    })
}

fn measure_all() {
    measure(
        "100 sums of n / 2 numbers",
        "n",
        &[20_000, 40_000, 60_000, 80_000, 100_000],
        &[("adding up", with_adding_up), ("range_sum", with_range_sum)],
    );
}
