fn chain(count: usize) -> Vec<usize> {
    (0..count)
        .map(|element| element.saturating_sub(1))
        .collect()
}

fn with_find(count: usize) -> std::time::Duration {
    let parents = chain(count);
    time_of(|| {
        (0..count)
            .rev()
            .map(|element| find(&parents, element))
            .sum::<usize>()
    })
}

fn with_find_and_shorten(count: usize) -> std::time::Duration {
    let mut parents = chain(count);
    time_of(|| {
        (0..count)
            .rev()
            .map(|element| find_and_shorten(&mut parents, element))
            .sum::<usize>()
    })
}

fn measure_all() {
    measure(
        "Finding the root for all n elements of a chain",
        "n",
        &[1000, 2500, 5000, 7500, 10000],
        &[
            ("find_and_shorten", with_find_and_shorten),
            ("find", with_find),
        ],
    );
}
