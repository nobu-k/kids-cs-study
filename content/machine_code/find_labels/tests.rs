fn test_a_loop() {
    let lines = [
        "again:",
        "load 0",
        "jump_if_zero end",
        "subtract 3",
        "jump again",
        "end:",
        "stop",
    ];
    let expected = HashMap::from([("again", 0), ("end", 4)]);
    check_equal("find_labels(&lines)", find_labels(&lines), expected);
}

fn test_no_labels() {
    let result = find_labels(&["stop"]);
    check_equal("find_labels(&[\"stop\"])", result, HashMap::new());
}

fn test_two_labels_at_the_same_place() {
    let lines = ["set 1", "first:", "second:", "stop"];
    let expected = HashMap::from([("first", 1), ("second", 1)]);
    check_equal("find_labels(&lines)", find_labels(&lines), expected);
}

fn main() {
    run_tests![
        test_a_loop,
        test_no_labels,
        test_two_labels_at_the_same_place
    ];
}
