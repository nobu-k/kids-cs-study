#[track_caller]
fn check(graph: Graph, expected: bool) {
    check_equal("g.has_cycle()", graph.has_cycle(), expected);
}

fn test_a_cycle() {
    check(directed(4, &[(0, 1), (1, 2), (2, 3), (3, 0)]), true);
}

fn test_two_ways_to_a_node_are_not_a_cycle() {
    check(directed(4, &[(0, 1), (0, 2), (1, 3), (2, 3)]), false);
    check(sample(), false);
}

fn test_a_cycle_that_does_not_contain_the_first_node() {
    check(directed(4, &[(0, 1), (1, 2), (2, 3), (3, 1)]), true);
}

fn test_a_cycle_that_cannot_be_reached_from_the_first_node() {
    check(directed(5, &[(0, 1), (2, 3), (3, 4), (4, 2)]), true);
}

fn test_tiny_cycles() {
    check(directed(2, &[(0, 1), (1, 0)]), true);
    check(directed(2, &[(0, 1), (1, 1)]), true);
}

fn test_no_edges() {
    check(Graph::new(3), false);
}

fn test_an_edge_to_an_earlier_search() {
    check(directed(3, &[(0, 1), (2, 0), (2, 1)]), false);
}

fn main() {
    run_tests![
        test_a_cycle,
        test_two_ways_to_a_node_are_not_a_cycle,
        test_a_cycle_that_does_not_contain_the_first_node,
        test_a_cycle_that_cannot_be_reached_from_the_first_node,
        test_tiny_cycles,
        test_no_edges,
        test_an_edge_to_an_earlier_search,
    ];
}
