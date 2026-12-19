type Edge = (u32, usize, usize);

#[track_caller]
fn check(node_count: usize, edges: &[Edge], expected: &[Edge]) {
    let what = format!("spanning_tree({node_count}, &{edges:?})");
    check_equal(&what, &spanning_tree(node_count, edges)[..], expected);
}

fn test_the_example() {
    let edges = [(4, 0, 1), (2, 0, 2), (1, 1, 2), (5, 1, 3), (8, 2, 3)];
    check(4, &edges, &[(1, 1, 2), (2, 0, 2), (5, 1, 3)]);
}

fn test_without_a_choice() {
    check(3, &[(7, 0, 1), (3, 1, 2)], &[(3, 1, 2), (7, 0, 1)]);
}

fn test_two_cables_between_the_same_houses() {
    check(2, &[(9, 0, 1), (6, 1, 0)], &[(6, 1, 0)]);
}

fn test_a_single_house() {
    check(1, &[], &[]);
}

fn test_two_groups_that_cannot_be_connected() {
    check(4, &[(1, 0, 1), (2, 2, 3)], &[(1, 0, 1), (2, 2, 3)]);
}

fn test_many_houses() {
    let mut edges = Vec::new();
    for a in 0..30 {
        for b in 0..a {
            edges.push((((a * 7 + b * 13) % 50 + 1) as u32, a, b));
        }
    }
    let tree = spanning_tree(30, &edges);
    check_equal("the number of chosen edges for 30 nodes", tree.len(), 29);
    let total: u32 = tree.iter().map(|&(price, _, _)| price).sum();
    check_equal("their total price", total, 78);
}

fn main() {
    run_tests![
        test_the_example,
        test_without_a_choice,
        test_two_cables_between_the_same_houses,
        test_a_single_house,
        test_two_groups_that_cannot_be_connected,
        test_many_houses,
    ];
}
