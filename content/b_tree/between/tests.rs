#[track_caller]
fn check(tree: &Node, low: u32, high: u32, expected: &[u32]) {
    let what = format!("between(&{}, {low}, {high})", text_of(tree));
    check_equal(&what, between(tree, low, high), expected.to_vec());
}

fn test_two_children() {
    check(&example(), 30, 60, &[30, 35, 40, 50, 60]);
}

fn test_everything() {
    check(&example(), 0, 99, &[5, 10, 20, 30, 35, 40, 50, 60, 70]);
}

fn test_inside_of_one_leaf() {
    check(&example(), 31, 39, &[35]);
}

fn test_only_the_root() {
    check(&example(), 15, 25, &[20]);
}

fn test_nothing() {
    check(&example(), 41, 49, &[]);
}

fn test_skips_the_other_children() {
    // The keys 36 are at wrong places. Who reads only the right child does not notice them.
    let tree = Node {
        keys: vec![20, 50],
        children: vec![Node::leaf(&[36]), Node::leaf(&[30, 35, 40]), Node::leaf(&[36])],
    };
    check(&tree, 30, 40, &[30, 35, 40]);
}

fn test_three_levels() {
    let parent = |key: u32, left: &[u32], right: &[u32]| Node {
        keys: vec![key],
        children: vec![Node::leaf(left), Node::leaf(right)],
    };
    let tree = Node {
        keys: vec![20],
        children: vec![parent(10, &[1, 2], &[11, 12]), parent(30, &[21, 22], &[31, 32])],
    };
    check(&tree, 12, 30, &[12, 20, 21, 22, 30]);
}

fn main() {
    run_tests![
        test_two_children,
        test_everything,
        test_inside_of_one_leaf,
        test_only_the_root,
        test_nothing,
        test_skips_the_other_children,
        test_three_levels
    ];
}
