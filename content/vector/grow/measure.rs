/// Appends `count` elements to your vector.
fn append(count: usize) -> std::time::Duration {
    time_of(|| {
        let mut vector = Vector::new();
        for i in 0..count {
            vector.push(i);
        }
        vector
    })
}

/// Grows by a single slot each time, instead of doubling the size.
fn append_slowly(count: usize) -> std::time::Duration {
    time_of(|| {
        let mut buffer: Vec<usize> = Vec::new();
        for i in 0..count {
            let mut larger = Vec::with_capacity(i + 1);
            larger.extend_from_slice(&buffer);
            larger.push(i);
            buffer = larger;
        }
        buffer
    })
}

fn measure_all() {
    measure(
        "Adding n elements one by one",
        "n",
        &[2000, 5000, 10000, 15000, 20000, 30000],
        &[
            ("double the size", append),
            ("one more slot each time", append_slowly),
        ],
    );
}
