fn measured(photos: usize) -> std::time::Duration {
    // All photos are different, so that every pair has to be compared.
    let numbers: Vec<i64> = (0..photos as i64).collect();
    time_of(|| has_duplicates(std::hint::black_box(&numbers)))
}

fn predicted(photos: usize) -> std::time::Duration {
    // Only 1,000 and 2,000 photos are measured here. Your function calculates the rest.
    let best_of = |count| {
        let times = (0..20).map(|_| measured(count).as_secs_f64());
        times.fold(f64::INFINITY, f64::min)
    };
    std::time::Duration::from_secs_f64(waiting_time(best_of(1000), best_of(2000), photos))
}

fn measure_all() {
    measure(
        "Comparing all photos",
        "photos",
        &[1000, 2000, 4000, 8000, 16000],
        &[("measured", measured), ("predicted", predicted)],
    );
}
