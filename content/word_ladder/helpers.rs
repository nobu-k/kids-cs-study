const WORDS: &str = "
cold cord card ward warm word wood good gold bold bald ball
call cell tell tall tale sale salt halt hate late lane line
fine find mind mine wine wind wild mild mile male made fade
face race rice nice dice dime time tame game gate warp harp
hard hare care core corn born barn bark dark dart cart echo
";

/// Returns the list of the words above.
fn words() -> Vec<&'static str> {
    WORDS.split_whitespace().collect()
}

/// Creates an index for the tests.
fn index_of(words: &[&str]) -> Index {
    let mut index = Index::new();
    for word in words {
        for i in 0..word.len() {
            let mut pattern = word.to_string();
            pattern.replace_range(i..i + 1, "_");
            index.entry(pattern).or_default().push(word.to_string());
        }
    }
    index
}
