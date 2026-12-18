#[track_caller]
fn check_order(graph: &Graph) {
    let Some(order) = graph.topological_order() else {
        panic!("g.topological_order(): expected a list of nodes, got None");
    };
    let mut sorted = order.clone();
    sorted.sort();
    let what = format!("the nodes in {order:?} (sorted by the test)");
    check_equal(&what, sorted, (0..graph.len()).collect());
    let position = |node| order.iter().position(|&other| other == node);
    for &source in &order {
        for &target in &graph.neighbors[source] {
            if position(target) <= position(source) {
                panic!("{source} has to be before {target}, but the order is {order:?}");
            }
        }
    }
}

fn test_get_dressed() {
    check_order(&directed(4, &[(0, 2), (1, 2), (1, 3)]));
}

fn test_only_one_order_is_possible() {
    let g = directed(4, &[(2, 0), (0, 3), (3, 1)]);
    let expected = Some(vec![2, 0, 3, 1]);
    check_equal("g.topological_order()", g.topological_order(), expected);
}

fn test_a_node_that_waits_for_several_others() {
    check_order(&sample());
    let edges = [(5, 0), (4, 0), (3, 0), (0, 1), (5, 1), (1, 2)];
    check_order(&directed(6, &edges));
}

fn test_nothing_has_to_wait() {
    check_order(&Graph::new(3));
}

fn test_a_cycle() {
    let g = directed(3, &[(0, 1), (1, 2), (2, 0)]);
    check_equal("g.topological_order()", g.topological_order(), None);
}

fn test_a_cycle_behind_other_nodes() {
    let g = directed(5, &[(0, 1), (1, 2), (2, 3), (3, 1), (0, 4)]);
    check_equal("g.topological_order()", g.topological_order(), None);
}

fn main() {
    run_tests![
        test_get_dressed,
        test_only_one_order_is_possible,
        test_a_node_that_waits_for_several_others,
        test_nothing_has_to_wait,
        test_a_cycle,
        test_a_cycle_behind_other_nodes,
    ];
}
