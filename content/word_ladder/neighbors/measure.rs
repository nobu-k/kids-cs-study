/// Returns words of five letters. Each of them consists of the letters a to j.
fn make_words(count: usize) -> Vec<String> {
    let to_letter = |digit: char| (b'a' + digit as u8 - b'0') as char;
    random_numbers(count)
        .iter()
        .map(|number| {
            format!("{:05}", number % 100000)
                .chars()
                .map(to_letter)
                .collect()
        })
        .collect()
}

fn with_index(count: usize) -> std::time::Duration {
    let words = make_words(count);
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let index = build_index(&words);
    time_of(|| {
        words[..20]
            .iter()
            .map(|word| neighbors(&index, word).len())
            .sum::<usize>()
    })
}

fn with_every_word(count: usize) -> std::time::Duration {
    let words = make_words(count);
    let count_neighbors = |word: &String| {
        words
            .iter()
            .filter(|other| is_one_step(word, other))
            .count()
    };
    time_of(|| words[..20].iter().map(count_neighbors).sum::<usize>())
}

fn measure_all() {
    measure(
        "The neighbors of 20 words in a list of n words",
        "n",
        &[500, 1000, 2500, 5000, 7500, 10000],
        &[
            ("index", with_index),
            ("compare with every word", with_every_word),
        ],
    );
}
