fn insert_all(numbers: Vec<i64>) -> std::time::Duration {
    time_of(|| {
        let mut tree = SearchTree::new();
        for &number in &numbers {
            tree.insert(number);
        }
        tree
    })
}

fn random_order(count: usize) -> std::time::Duration {
    insert_all(random_numbers(count))
}

fn ascending_order(count: usize) -> std::time::Duration {
    insert_all((0..count as i64).collect())
}

fn measure_all() {
    measure(
        "Inserting n elements into a search tree",
        "n",
        &[250, 500, 1000, 1500, 2000],
        &[
            ("random order", random_order),
            ("ascending order", ascending_order),
        ],
    );
}
