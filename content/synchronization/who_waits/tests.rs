#[track_caller]
fn check(events: &[(&str, &str)], places: usize, expected: (Vec<&str>, Vec<&str>)) {
    let what = format!("who_waits(&{events:?}, {places:?})");
    check_equal(&what, who_waits(events, places), expected);
}

fn test_two_places() {
    check(
        &[
            ("enter", "Ana"),
            ("enter", "Ben"),
            ("enter", "Cem"),
            ("leave", "Ana"),
        ],
        2,
        (vec!["Ben", "Cem"], vec![]),
    );
}

fn test_a_lock() {
    check(
        &[("enter", "Ana"), ("enter", "Ben"), ("enter", "Cem")],
        1,
        (vec!["Ana"], vec!["Ben", "Cem"]),
    );
}

fn test_enough_room() {
    check(
        &[("enter", "Ana"), ("enter", "Ben"), ("leave", "Ana")],
        5,
        (vec!["Ben"], vec![]),
    );
}

fn test_everybody_goes() {
    check(
        &[
            ("enter", "Ana"),
            ("enter", "Ben"),
            ("leave", "Ana"),
            ("leave", "Ben"),
        ],
        1,
        (vec![], vec![]),
    );
}

fn main() {
    run_tests![
        test_two_places,
        test_a_lock,
        test_enough_room,
        test_everybody_goes,
    ];
}
