/// With this order, each new element has to rise to the top.
fn descending(count: usize) -> Vec<usize> {
    (0..count).rev().collect()
}

fn with_heapify(count: usize) -> std::time::Duration {
    let numbers = descending(count);
    time_of(|| MinHeap::from_vec(numbers.clone()))
}

fn with_push(count: usize) -> std::time::Duration {
    let numbers = descending(count);
    time_of(|| {
        let mut heap = MinHeap::new();
        for &number in &numbers {
            heap.push(number);
        }
        heap
    })
}

fn measure_all() {
    measure(
        "Creating a heap with n elements",
        "n",
        &[10000, 25000, 50000, 75000, 100000],
        &[("heapify", with_heapify), ("push, one by one", with_push)],
    );
}
