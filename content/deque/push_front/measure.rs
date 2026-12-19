fn with_deque(count: usize) -> std::time::Duration {
    time_of(|| {
        let mut deque = Deque::new();
        for i in 0..count {
            deque.push_front(i);
        }
        deque
    })
}

fn with_vec(count: usize) -> std::time::Duration {
    time_of(|| {
        let mut numbers = Vec::new();
        for i in 0..count {
            numbers.insert(0, i);
        }
        numbers
    })
}

fn measure_all() {
    measure(
        "Adding n elements at the front",
        "n",
        &[2500, 5000, 10000, 20000, 30000],
        &[("deque", with_deque), ("Rust Vec", with_vec)],
    );
}
