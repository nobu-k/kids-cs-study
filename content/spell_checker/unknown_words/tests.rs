#[track_caller]
fn check(text: &str, expected: &[&str]) {
    let dictionary = HashSet::from(["the", "dog", "and", "cat", "mouse"]);
    let expected: Vec<String> = expected.iter().map(|word| word.to_string()).collect();
    check_equal(
        &format!("unknown_words({text:?}, dictionary)"),
        unknown_words(text, &dictionary),
        expected,
    );
}

fn test_all_words_are_right() {
    check("The dog and the cat.", &[]);
}

fn test_one_mistake() {
    check("the dgo and the cat", &["dgo"]);
}

fn test_several_mistakes_in_the_order_of_the_text() {
    check("The mose, the kat and the dog", &["mose", "kat"]);
}

fn test_the_same_mistake_twice() {
    check("The dog and teh cat and teh mouse", &["teh"]);
}

fn test_an_empty_text() {
    check("", &[]);
}

fn main() {
    run_tests![
        test_all_words_are_right,
        test_one_mistake,
        test_several_mistakes_in_the_order_of_the_text,
        test_the_same_mistake_twice,
        test_an_empty_text,
    ];
}
