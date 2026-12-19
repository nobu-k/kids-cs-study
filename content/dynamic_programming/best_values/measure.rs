fn items_for(count: usize) -> Vec<(usize, u32)> {
    (0..count)
        .map(|i| (1 + i * 7 % 13, 1 + i as u32 * 11 % 17))
        .collect()
}

/// Tries all combinations of the items.
fn best_by_trying(items: &[(usize, u32)], capacity: usize) -> u32 {
    let Some((&(weight, value), others)) = items.split_first() else {
        return 0;
    };
    let mut best = best_by_trying(others, capacity);
    if weight <= capacity {
        best = best.max(value + best_by_trying(others, capacity - weight));
    }
    best
}

fn measure_all() {
    measure(
        "Packing n items into a knapsack with capacity 60",
        "n",
        &[5, 10, 14, 17, 19, 21, 22, 23],
        &[
            ("table", |count| {
                time_of(|| best_values(&items_for(count), 60))
            }),
            ("all combinations", |count| {
                time_of(|| best_by_trying(&items_for(count), 60))
            }),
        ],
    );
}
