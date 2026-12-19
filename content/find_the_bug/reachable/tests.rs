#[track_caller]
fn check(neighbors: &[&[usize]], expected: &[usize]) {
    let what = format!("reachable(&{neighbors:?}, 0)");
    let neighbors: Vec<Vec<usize>> = neighbors.iter().map(|nodes| nodes.to_vec()).collect();
    check_equal(&what, reachable(&neighbors, 0).as_slice(), expected);
}

fn test_a_chain() {
    check(&[&[1], &[0, 2], &[1]], &[0, 1, 2]);
}

fn test_a_diamond() {
    check(
        &[&[1, 2], &[0, 3], &[0, 3], &[1, 2, 4], &[3]],
        &[0, 1, 2, 3, 4],
    );
}

fn test_a_node_that_cannot_be_reached() {
    check(&[&[1], &[0], &[]], &[0, 1]);
}

fn test_many_diamonds() {
    let mut neighbors = Vec::new();
    for top in (0..36).step_by(3) {
        neighbors.extend([vec![top + 1, top + 2], vec![top + 3], vec![top + 3]]);
    }
    neighbors.push(vec![]);
    let length = reachable(&neighbors, 0).len();
    check_equal(
        "the number of nodes in the result for a graph with 12 diamonds",
        length,
        37,
    );
}

fn main() {
    run_tests![
        test_a_chain,
        test_a_diamond,
        test_a_node_that_cannot_be_reached,
        test_many_diamonds,
    ];
}
