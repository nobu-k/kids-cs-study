fn test_three_components() {
    let g = undirected(7, &[(0, 1), (0, 2), (1, 2), (3, 4), (4, 5)]);
    let expected = vec![0, 0, 0, 1, 1, 1, 2];
    check_equal("g.components()", g.components(), expected);
}

fn test_everything_is_connected() {
    let g = undirected(4, &[(0, 3), (3, 1), (1, 2)]);
    check_equal("g.components()", g.components(), vec![0, 0, 0, 0]);
}

fn test_nothing_is_connected() {
    check_equal("g.components()", Graph::new(3).components(), vec![0, 1, 2]);
}

fn test_components_whose_numbers_are_mixed() {
    let g = undirected(6, &[(0, 4), (1, 3), (3, 5)]);
    let expected = vec![0, 1, 2, 1, 0, 1];
    check_equal("g.components()", g.components(), expected);
}

fn test_an_empty_graph() {
    check_equal("g.components()", Graph::new(0).components(), vec![]);
}

fn main() {
    run_tests![
        test_three_components,
        test_everything_is_connected,
        test_nothing_is_connected,
        test_components_whose_numbers_are_mixed,
        test_an_empty_graph,
    ];
}
