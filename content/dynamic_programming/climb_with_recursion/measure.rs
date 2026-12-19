fn measure_all() {
    measure(
        "Climbing n steps",
        "n",
        &[5, 10, 15, 20, 25, 28, 31, 33, 34],
        &[("recursion", |steps| time_of(|| climb_with_recursion(steps)))],
    );
}
