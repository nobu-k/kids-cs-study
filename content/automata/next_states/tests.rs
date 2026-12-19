fn table() -> WideTable {
    HashMap::from([
        (('a', '0'), vec!['a', 'b']),
        (('a', '1'), vec!['a']),
        (('b', '1'), vec!['c']),
    ])
}

#[track_caller]
fn check(states: &str, character: char, expected: &str) {
    let result = next_states(&table(), &states.chars().collect(), character);
    let what = format!("next_states(&table, the states {states:?}, {character:?})");
    check_equal(&what, result, expected.chars().collect());
}

fn test_one_state() {
    check("a", '0', "ab");
    check("a", '1', "a");
}

fn test_several_states() {
    check("ab", '1', "ac");
}

fn test_a_dead_end() {
    check("c", '1', "");
    check("ac", '0', "ab");
}

fn test_whole_texts() {
    for (text, expected) in [("1101", true), ("01", true), ("010", false), ("", false)] {
        let result = accepts_any(&table(), 'a', 'c', text);
        check_equal(
            &format!("accepts_any(&table, 'a', 'c', {text:?})"),
            result,
            expected,
        );
    }
}

fn main() {
    run_tests![
        test_one_state,
        test_several_states,
        test_a_dead_end,
        test_whole_texts,
    ];
}
