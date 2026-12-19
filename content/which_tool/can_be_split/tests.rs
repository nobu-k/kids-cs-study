#[track_caller]
fn check(text: &str, words: &str, expected: bool) {
    let words: Vec<&str> = words.split_whitespace().collect();
    check_equal(
        &format!("can_be_split({text:?}, {words:?})"),
        can_be_split(text, &words),
        expected,
    );
}

fn test_two_words() {
    check("goodmorning", "good morning night", true);
}

fn test_one_word() {
    check("hello", "hello", true);
}

fn test_unknown_words() {
    check("goodevening", "good morning night", false);
    check("goodmorningx", "good morning night", false);
}

fn test_a_word_can_occur_twice() {
    check("byebye", "bye", true);
}

fn test_the_longest_word_is_a_dead_end() {
    check("themen", "the them men", true);
    check("carpetsit", "carpet carpets sit", true);
}

fn test_the_shortest_word_is_a_dead_end() {
    check("carpetsit", "car carpet sit", true);
}

fn test_an_empty_text() {
    check("", "good morning", true);
}

fn test_many_possibilities() {
    let text = "na".repeat(32) + "batman";
    check_fast("can_be_split with many possibilities", || {
        check(&text, "na nana nanana bat", false);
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
