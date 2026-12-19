/// Returns a sorted vector with the even numbers up to 2 * count, and 1000 numbers to look for.
fn prepare(count: usize) -> (Vector<i64>, Vec<i64>) {
    let mut vector = Vector::new();
    for i in 0..count as i64 {
        vector.push(2 * i);
    }
    let wanted = random_numbers(1000);
    let wanted = wanted.iter().map(|number| number % (2 * count as i64));
    (vector, wanted.collect())
}

fn with_binary_search(count: usize) -> std::time::Duration {
    let (vector, wanted) = prepare(count);
    time_of(|| {
        wanted
            .iter()
            .filter_map(|value| vector.binary_search(value))
            .sum::<usize>()
    })
}

fn with_index_of(count: usize) -> std::time::Duration {
    let (vector, wanted) = prepare(count);
    time_of(|| {
        wanted
            .iter()
            .filter_map(|value| vector.index_of(value))
            .sum::<usize>()
    })
}

fn measure_all() {
    measure(
        "Looking for 1000 values among n elements",
        "n",
        &[500, 1000, 2000, 4000, 8000],
        &[
            ("binary_search", with_binary_search),
            ("index_of", with_index_of),
        ],
    );
}
