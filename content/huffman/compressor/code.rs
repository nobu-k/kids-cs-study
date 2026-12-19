use std::io::Read;

const TEXT: &str = "It was the best of times, it was the worst of times, it was the age of wisdom,
it was the age of foolishness, it was the epoch of belief, it was the epoch of
incredulity, it was the season of Light, it was the season of Darkness.";

fn main() {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).unwrap();
    if text.is_empty() {
        text = TEXT.to_owned();
    }
    let counts = count_letters(&text);
    if counts.len() < 2 {
        println!("Please use a text with at least two different letters.");
        return;
    }
    let tree = build_tree(&counts);
    let codes = letter_codes(&tree);
    let bits = encode(&text, &codes);

    println!("letter   count   code");
    let mut letters: Vec<char> = counts.keys().copied().collect();
    letters.sort_by_key(|letter| (usize::MAX - counts[letter], *letter));
    for letter in letters {
        println!(
            "{:<6} {:>7}   {}",
            format!("{letter:?}"),
            counts[&letter],
            codes[&letter]
        );
    }

    let before = 8 * text.len();
    println!("\nbefore: {before} bits");
    println!(
        "after:  {} bits, {} % of the original",
        bits.len(),
        100 * bits.len() / before
    );
    println!("decoded correctly: {}", decode(&bits, &tree) == text);
}
