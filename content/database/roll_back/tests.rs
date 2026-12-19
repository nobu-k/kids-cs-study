#[track_caller]
fn check(
    data: &[(&'static str, i32)],
    changes: &[(&'static str, Option<i32>)],
    expected: &[(&'static str, i32)],
) {
    let mut data: Data = data.iter().copied().collect();
    let what = format!("the data after roll_back(&mut {data:?}, &{changes:?})");
    roll_back(&mut data, changes);
    check_equal(&what, data, expected.iter().copied().collect());
}

fn test_one_change() {
    let expected = [("Ana", 100), ("Ben", 20)];
    check(
        &[("Ana", 50), ("Ben", 20)],
        &[("Ana", Some(100))],
        &expected,
    );
}

fn test_changed_twice() {
    let changes = [("Ana", Some(100)), ("Ana", Some(50))];
    check(&[("Ana", 10)], &changes, &[("Ana", 100)]);
}

fn test_a_new_key() {
    check(
        &[("Ana", 100), ("Cem", 5)],
        &[("Cem", None)],
        &[("Ana", 100)],
    );
    check(&[("Cem", 7)], &[("Cem", None), ("Cem", Some(5))], &[]);
}

fn test_nothing_to_undo() {
    check(&[("Ana", 100)], &[], &[("Ana", 100)]);
}

fn main() {
    run_tests![
        test_one_change,
        test_changed_twice,
        test_a_new_key,
        test_nothing_to_undo,
    ];
}
