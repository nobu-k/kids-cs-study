fn find_all(parents: &[usize]) -> usize {
    (0..parents.len())
        .map(|element| find(parents, element))
        .sum()
}

fn with_union(count: usize) -> std::time::Duration {
    let mut parents: Vec<usize> = (0..count).collect();
    for element in 1..count {
        union(&mut parents, element, element - 1);
    }
    time_of(|| find_all(&parents))
}

fn with_union_by_size(count: usize) -> std::time::Duration {
    let mut parents: Vec<usize> = (0..count).collect();
    let mut sizes = vec![1; count];
    for element in 1..count {
        union_by_size(&mut parents, &mut sizes, element, element - 1);
    }
    time_of(|| find_all(&parents))
}

fn measure_all() {
    measure(
        "Calling find for n elements after n unions",
        "n",
        &[1000, 2500, 5000, 7500, 10000],
        &[("union_by_size", with_union_by_size), ("union", with_union)],
    );
}
