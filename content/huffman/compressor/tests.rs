const TEXT: &str = "It was the best of times, it was the worst of times, it was the age of wisdom,
it was the age of foolishness, it was the epoch of belief, it was the epoch of
incredulity, it was the season of Light, it was the season of Darkness.";

fn test_how_much_smaller() {
    // You can paste your own text into the standard input.
    let mut text = std::io::read_to_string(std::io::stdin()).unwrap();
    if count_letters(&text).len() < 2 {
        text = TEXT.to_owned();
    }
    let (bits, tree) = compress(&text);
    let (counts, codes) = (count_letters(&text), letter_codes(&tree));
    let mut letters: Vec<char> = counts.keys().copied().collect();
    letters.sort_by_key(|letter| (std::cmp::Reverse(counts[letter]), *letter));
    for letter in letters.iter().take(8) {
        let name = format!("{letter:?}");
        println!(
            "      {name:<6} {:>7} times   {}",
            counts[letter], codes[letter]
        );
    }
    let (before, after) = (8 * text.len(), bits.len());
    let percent = 100 * after / before;
    println!("      before: {before} bits, after: {after} bits, {percent} % of the original");
    check_equal(
        "Is the decoded text the same?",
        decode(&bits, &tree) == text,
        true,
    );
}

fn test_the_number_of_bits() {
    let (bits, tree) = compress("aaaabbc");
    check_equal(
        "the number of bits of compress(\"aaaabbc\")",
        bits.len(),
        10,
    );
    check_equal("the decoded text", decode(&bits, &tree).as_str(), "aaaabbc");
}

fn test_equally_frequent_letters() {
    let (bits, _) = compress("abcdefgh");
    check_equal(
        "the number of bits of compress(\"abcdefgh\")",
        bits.len(),
        24,
    );
}

fn main() {
    run_tests![
        test_how_much_smaller,
        test_the_number_of_bits,
        test_equally_frequent_letters,
    ];
}
