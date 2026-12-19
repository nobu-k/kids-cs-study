fn test_one_is_the_most_frequent() {
    let followers = BTreeMap::from([("river", 1), ("fox", 2)]);
    let what = "most_likely of river: 1 and fox: 2";
    check_equal(what, most_likely(&followers), "fox");
}

fn test_the_same_count() {
    let followers = BTreeMap::from([("owl", 3), ("bear", 3), ("fox", 1)]);
    let what = "most_likely of owl: 3, bear: 3 and fox: 1";
    check_equal(what, most_likely(&followers), "bear");
}

fn test_write_a_text() {
    let story = story();
    let counts = count_followers(&story);
    let mut text = vec!["in"];
    while text.len() < 16 {
        text.push(most_likely(&counts[text[text.len() - 1]]));
    }
    println!("      {}", text.join(" "));
    let expected = vec!["in", "the", "fox", "likes", "the"];
    check_equal("the first words", text[..5].to_vec(), expected);
}

fn main() {
    run_tests![
        test_one_is_the_most_frequent,
        test_the_same_count,
        test_write_a_text,
    ];
}
