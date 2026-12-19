#[track_caller]
fn check(parents: &BTreeMap<u32, u32>, process: u32, expected: Vec<u32>) {
    let what = format!("descendants(&{parents:?}, {process:?})");
    check_equal(&what, descendants(parents, process), expected);
}

fn test_the_terminal() {
    check(
        &BTreeMap::from([(20, 1), (22, 1), (31, 20), (45, 31), (60, 22)]),
        20,
        vec![20, 31, 45],
    );
}

fn test_no_children() {
    check(&BTreeMap::from([(20, 1), (22, 1), (31, 20)]), 31, vec![31]);
}

fn test_everybody() {
    check(
        &BTreeMap::from([(2, 1), (3, 2), (4, 2), (5, 3)]),
        1,
        vec![1, 2, 3, 4, 5],
    );
}

fn main() {
    run_tests![test_the_terminal, test_no_children, test_everybody,];
}
