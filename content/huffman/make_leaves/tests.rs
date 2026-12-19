#[track_caller]
fn check(counts: &[(char, usize)], expected: &[(usize, usize, char)]) {
    let what = format!("the items of make_leaves of {counts:?}, the smallest one first");
    let mut heap = make_leaves(&counts.iter().copied().collect());
    let mut items = Vec::new();
    while let Some(item) = heap.pop() {
        items.push(item);
    }
    let expected: Vec<(usize, usize, Tree)> = expected
        .iter()
        .map(|&(count, number, letter)| (count, number, Tree::Leaf(letter)))
        .collect();
    check_equal(&what, items, expected);
}

fn test_different_counts() {
    let counts = [('a', 5), ('b', 1), ('c', 3)];
    check(&counts, &[(1, 1, 'b'), (3, 2, 'c'), (5, 0, 'a')]);
}

fn test_equal_counts() {
    let counts = [('c', 1), ('a', 1), ('b', 1)];
    check(&counts, &[(1, 0, 'a'), (1, 1, 'b'), (1, 2, 'c')]);
}

fn main() {
    run_tests![test_different_counts, test_equal_counts];
}
