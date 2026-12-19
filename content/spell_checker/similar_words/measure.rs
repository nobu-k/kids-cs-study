/// Returns words of six letters. Each of them consists of the letters a to j.
fn make_words(count: usize) -> Vec<String> {
    let to_letter = |digit: char| (b'a' + digit as u8 - b'0') as char;
    random_numbers(count)
        .iter()
        .map(|number| format!("{number:06}").chars().map(to_letter).collect())
        .collect()
}

fn with_trie(count: usize) -> std::time::Duration {
    let words = make_words(count);
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let root = make_trie(&words);
    time_of(|| similar_words("abcdef", &root, 1))
}

fn with_list(count: usize) -> std::time::Duration {
    let words = make_words(count);
    let typed: Vec<char> = "abcdef".chars().collect();
    let distance = |word: &str| {
        let first: Vec<usize> = (0..=typed.len()).collect();
        let rows = |row: Vec<usize>, letter| next_row(&row, letter, &typed);
        word.chars().fold(first, rows)[typed.len()]
    };
    time_of(|| words.iter().filter(|word| distance(word) <= 1).count())
}

fn measure_all() {
    measure(
        "Finding similar words in a dictionary with n words",
        "n",
        &[5000, 10000, 20000, 30000, 40000],
        &[("trie", with_trie), ("every word", with_list)],
    );
}
