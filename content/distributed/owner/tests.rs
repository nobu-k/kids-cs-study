#[track_caller]
fn check(place: u32, expected: u32) {
    let what = format!("owner(&[10, 35, 70], {place})");
    check_equal(&what, owner(&[10, 35, 70], place), expected);
}

fn test_the_next_one() {
    check(20, 35);
    check(36, 70);
}

fn test_exactly_there() {
    check(70, 70);
    check(10, 10);
}

fn test_once_around() {
    check(90, 10);
    check(0, 10);
}

fn test_a_new_computer() {
    let moves = |&place: &u32| owner(&[10, 35, 70], place) != owner(&[10, 35, 50, 70], place);
    let moved: Vec<u32> = (0..100).filter(moves).collect();
    check_equal(
        "what moves if a computer is added at 50",
        moved,
        (36..51).collect(),
    );
}

fn main() {
    run_tests![
        test_the_next_one,
        test_exactly_there,
        test_once_around,
        test_a_new_computer,
    ];
}
