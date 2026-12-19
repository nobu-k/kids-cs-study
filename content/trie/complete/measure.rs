/// Returns words of six letters. Each of them consists of the letters a to j.
fn make_words(count: usize) -> Vec<String> {
    let to_letter = |digit: char| (b'a' + digit as u8 - b'0') as char;
    random_numbers(count)
        .iter()
        .map(|number| format!("{number:06}").chars().map(to_letter).collect())
        .collect()
}

fn with_trie(count: usize) -> std::time::Duration {
    let mut trie = Trie::new();
    for word in make_words(count) {
        trie.insert(&word);
    }
    let words = make_words(50);
    time_of(|| {
        words
            .iter()
            .map(|word| trie.complete(&word[..3]).len())
            .sum::<usize>()
    })
}

fn with_list(count: usize) -> std::time::Duration {
    let mut all_words = make_words(count);
    all_words.sort();
    let find = |beginning: &str| -> Vec<String> {
        all_words
            .iter()
            .filter(|word| word.starts_with(beginning))
            .cloned()
            .collect()
    };
    let words = make_words(50);
    time_of(|| {
        words
            .iter()
            .map(|word| find(&word[..3]).len())
            .sum::<usize>()
    })
}

fn measure_all() {
    measure(
        "Completing 50 beginnings with n words",
        "n",
        &[5000, 10000, 20000, 30000, 40000],
        &[("trie", with_trie), ("list of all words", with_list)],
    );
}
