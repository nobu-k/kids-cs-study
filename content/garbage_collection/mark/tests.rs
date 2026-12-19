#[track_caller]
fn check(memory: &[(u32, &[u32])], roots: &[u32], expected: &[u32]) {
    let memory = memory
        .iter()
        .map(|(number, others)| (*number, others.to_vec()));
    let memory: Memory = memory.collect();
    let what = format!("mark({memory:?}, {roots:?})");
    check_equal(
        &what,
        mark(&memory, roots),
        expected.iter().copied().collect(),
    );
}

fn test_the_example() {
    check(
        &[(1, &[2, 3]), (2, &[]), (3, &[]), (4, &[3])],
        &[1],
        &[1, 2, 3],
    );
}

fn test_a_long_chain() {
    check(
        &[(1, &[2]), (2, &[3]), (3, &[4]), (4, &[])],
        &[2],
        &[2, 3, 4],
    );
}

fn test_a_circle() {
    check(&[(1, &[2]), (2, &[1]), (3, &[4]), (4, &[3])], &[1], &[1, 2]);
}

fn test_several_roots() {
    check(
        &[(1, &[]), (2, &[3]), (3, &[]), (4, &[])],
        &[1, 2],
        &[1, 2, 3],
    );
}

fn test_no_roots() {
    check(&[(1, &[2]), (2, &[1])], &[], &[]);
}

fn main() {
    run_tests![
        test_the_example,
        test_a_long_chain,
        test_a_circle,
        test_several_roots,
        test_no_roots,
    ];
}
