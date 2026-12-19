/// Returns the distance and the word for all words with a distance of at most `limit`.
fn similar_words(word: &str, root: &Node, limit: usize) -> Vec<(usize, String)> {
    let word: Vec<char> = word.chars().collect();
    let row: Vec<usize> = (0..=word.len()).collect();
    let mut found = Vec::new();
    visit(root, "", &row, &word, limit, &mut found);
    found
}

/// Adds the similar words at `node` and below it to `found`. `row` belongs to `letters`.
fn visit(
    node: &Node,
    letters: &str,
    row: &[usize],
    word: &[char],
    limit: usize,
    found: &mut Vec<(usize, String)>,
) {
    //: begin
    let distance = row[row.len() - 1];
    if node.is_word && distance <= limit {
        found.push((distance, letters.to_owned()));
    }
    if row.iter().any(|&entry| entry <= limit) {
        for (&letter, child) in &node.children {
            let letters = format!("{letters}{letter}");
            visit(
                child,
                &letters,
                &next_row(row, letter, word),
                word,
                limit,
                found,
            );
        }
    }
    //: end
}
