fn climb_with_recursion(steps: usize) -> u64 {
    if steps < 2 {
        return 1;
    }
    climb_with_recursion(steps - 1) + climb_with_recursion(steps - 2)
}

fn measure_all() {
    measure(
        "Climbing n steps",
        "n",
        &[5, 10, 15, 20, 25, 28, 31, 33, 34],
        &[
            ("table", |steps| time_of(|| climb_stairs(steps))),
            ("recursion", |steps| time_of(|| climb_with_recursion(steps))),
        ],
    );
}
