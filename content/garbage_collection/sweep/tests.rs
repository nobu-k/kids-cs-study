#[track_caller]
fn check(memory: &[(u32, &[u32])], roots: &[u32], removed: usize, left: &[u32]) {
    let memory = memory
        .iter()
        .map(|(number, others)| (*number, others.to_vec()));
    let mut memory: Memory = memory.collect();
    let what = format!("sweep(&mut {memory:?}, &{roots:?})");
    check_equal(&what, sweep(&mut memory, roots), removed);
    let numbers: Vec<u32> = memory.into_keys().collect();
    check_equal("the objects after that", numbers, left.to_vec());
}

fn test_one_object() {
    check(
        &[(1, &[2, 3]), (2, &[]), (3, &[]), (4, &[3])],
        &[1],
        1,
        &[1, 2, 3],
    );
}

fn test_a_circle() {
    check(&[(1, &[]), (2, &[3]), (3, &[2])], &[1], 2, &[1]);
}

fn test_no_garbage() {
    check(&[(1, &[2]), (2, &[])], &[1], 0, &[1, 2]);
}

fn test_only_garbage() {
    check(&[(1, &[2]), (2, &[])], &[], 2, &[]);
}

fn main() {
    run_tests![
        test_one_object,
        test_a_circle,
        test_no_garbage,
        test_only_garbage,
    ];
}
