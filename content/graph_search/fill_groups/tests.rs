#[track_caller]
fn check(graph: &Graph, start: usize, expected: &[usize]) {
    let mut groups = vec![None; graph.len()];
    let what = format!("g.fill_groups({start}, &mut groups)");
    check_equal(&what, graph.fill_groups(start, &mut groups), true);
    let expected = expected.iter().copied().map(Some).collect();
    check_equal(&format!("the groups after {what}"), groups, expected);
}

#[track_caller]
fn check_impossible(graph: &Graph) {
    let result = graph.fill_groups(0, &mut vec![None; graph.len()]);
    check_equal("g.fill_groups(0, &mut groups)", result, false);
}

fn test_two_neighbors() {
    check(&undirected(2, &[(0, 1)]), 0, &[0, 1]);
    check(&undirected(2, &[(0, 1)]), 1, &[1, 0]);
}

fn test_a_circle_with_an_even_length() {
    let g = undirected(4, &[(0, 1), (1, 2), (2, 3), (3, 0)]);
    check(&g, 0, &[0, 1, 0, 1]);
}

fn test_a_circle_with_an_odd_length() {
    check_impossible(&undirected(3, &[(0, 1), (1, 2), (2, 0)]));
    let edges = [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 1)];
    check_impossible(&undirected(6, &edges));
}

fn test_a_tree() {
    let g = undirected(6, &[(0, 1), (0, 2), (1, 3), (1, 4), (2, 5)]);
    check(&g, 0, &[0, 1, 1, 0, 0, 0]);
}

fn test_nodes_that_cannot_be_reached() {
    let mut groups = vec![None; 4];
    undirected(4, &[(0, 1), (2, 3)]).fill_groups(0, &mut groups);
    check_equal("the groups", groups, vec![Some(0), Some(1), None, None]);
}

fn main() {
    run_tests![
        test_two_neighbors,
        test_a_circle_with_an_even_length,
        test_a_circle_with_an_odd_length,
        test_a_tree,
        test_nodes_that_cannot_be_reached,
    ];
}
