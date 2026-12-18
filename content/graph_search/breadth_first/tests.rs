fn test_follow_a_single_way() {
    let g = directed(4, &[(0, 1), (1, 2), (2, 3)]);
    check_equal("g.breadth_first(0)", g.breadth_first(0), vec![0, 1, 2, 3]);
}

fn test_visit_the_nearest_nodes_first() {
    let expected = vec![0, 1, 2, 3, 4];
    check_equal("g.breadth_first(0)", sample().breadth_first(0), expected);
    let g = directed(6, &[(0, 1), (1, 2), (2, 3), (0, 4), (4, 5)]);
    let expected = vec![0, 1, 4, 2, 5, 3];
    check_equal("g.breadth_first(0)", g.breadth_first(0), expected);
}

fn test_visit_each_node_only_once() {
    // Three ways lead from 0 to 4.
    let g = directed(5, &[(0, 1), (0, 2), (0, 3), (1, 4), (2, 4), (3, 4)]);
    let expected = vec![0, 1, 2, 3, 4];
    check_equal("g.breadth_first(0)", g.breadth_first(0), expected);
}

fn test_do_not_walk_in_circles() {
    let g = directed(3, &[(0, 1), (1, 2), (2, 0)]);
    check_equal("g.breadth_first(1)", g.breadth_first(1), vec![1, 2, 0]);
}

fn test_nodes_that_cannot_be_reached() {
    let expected = vec![2, 4, 3];
    check_equal("g.breadth_first(2)", sample().breadth_first(2), expected);
    check_equal("g.breadth_first(3)", sample().breadth_first(3), vec![3]);
}

fn main() {
    run_tests![
        test_follow_a_single_way,
        test_visit_the_nearest_nodes_first,
        test_visit_each_node_only_once,
        test_do_not_walk_in_circles,
        test_nodes_that_cannot_be_reached,
    ];
}
