#[track_caller]
fn check(text: &str, first: &str, second: &str, expected: &str) {
    let parts: Vec<String> = text.split(' ').map(str::to_owned).collect();
    let expected = expected.split(' ').map(str::to_owned).collect();
    let what = format!("merge_pair(&{parts:?}, {first:?}, {second:?})");
    check_equal(&what, merge_pair(&parts, first, second), expected);
}

fn test_the_example() {
    check("l o w _ l o w e r", "l", "o", "lo w _ lo w e r");
    check("lo w _ lo w e r", "lo", "w", "low _ low e r");
}

fn test_three_equal_parts() {
    check("a a a b", "a", "a", "aa a b");
}

fn test_at_the_end() {
    check("x y l", "l", "o", "x y l");
    check("x l o", "l", "o", "x lo");
}

fn test_tokens_of_the_story() {
    let text = story().join("_");
    let mut parts: Vec<String> = text.chars().map(String::from).collect();
    for _ in 0..25 {
        let mut counts: BTreeMap<(String, String), usize> = BTreeMap::new();
        for pair in parts.windows(2) {
            *counts
                .entry((pair[0].clone(), pair[1].clone()))
                .or_default() += 1;
        }
        let most = *counts.values().max().unwrap();
        let (first, second) = counts
            .into_iter()
            .find(|(_, count)| *count == most)
            .unwrap()
            .0;
        parts = merge_pair(&parts, &first, &second);
    }
    let mut tokens = parts.clone();
    tokens.sort_by_key(|token| (std::cmp::Reverse(token.len()), token.clone()));
    tokens.dedup();
    println!("      the longest tokens: {}", tokens[..12].join("  "));
    let found = tokens.iter().any(|token| token.contains("the_"));
    check_equal("Did it find the token the_?", found, true);
    check_equal("Is the text still the same?", parts.concat() == text, true);
}

fn main() {
    run_tests![
        test_the_example,
        test_three_equal_parts,
        test_at_the_end,
        test_tokens_of_the_story,
    ];
}
