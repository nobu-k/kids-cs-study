#[track_caller]
fn check(text: &str, words: &str, expected: Option<&str>) {
    let words: Vec<&str> = words.split_whitespace().collect();
    check_equal(
        &format!("add_spaces({text:?}, {words:?})"),
        add_spaces(text, &words),
        expected.map(str::to_owned),
    );
}

fn test_two_words() {
    check("goodmorning", "good morning night", Some("good morning"));
}

fn test_one_word() {
    check("hello", "hello", Some("hello"));
}

fn test_unknown_words() {
    check("goodevening", "good morning night", None);
    check("goodmorningx", "good morning night", None);
}

fn test_a_word_can_occur_twice() {
    check("byebye", "bye", Some("bye bye"));
}

fn test_the_longest_word_is_a_dead_end() {
    check("themen", "the them men", Some("the men"));
    check("carpetsit", "carpet carpets sit", Some("carpet sit"));
}

fn test_the_shortest_word_is_a_dead_end() {
    check("carpetsit", "car carpet sit", Some("carpet sit"));
}

fn test_an_empty_text() {
    check("", "good morning", Some(""));
}

fn test_many_possibilities() {
    let text = "na".repeat(32) + "batman";
    check_fast("add_spaces with many possibilities", || {
        check(&text, "na nana nanana bat", None);
    });
}

fn main() {
    run_tests![
        test_two_words,
        test_one_word,
        test_unknown_words,
        test_a_word_can_occur_twice,
        test_the_longest_word_is_a_dead_end,
        test_the_shortest_word_is_a_dead_end,
        test_an_empty_text,
        test_many_possibilities,
    ];
}
