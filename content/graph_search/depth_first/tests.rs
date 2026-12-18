fn test_follow_a_single_way() {
    let g = directed(4, &[(0, 1), (1, 2), (2, 3)]);
    check_equal("g.depth_first(0)", g.depth_first(0), vec![0, 1, 2, 3]);
}

fn test_go_into_the_depth_first() {
    let expected = vec![0, 1, 3, 4, 2];
    check_equal("g.depth_first(0)", sample().depth_first(0), expected);
}

fn test_start_somewhere_else() {
    check_equal("g.depth_first(2)", sample().depth_first(2), vec![2, 4, 3]);
    check_equal("g.depth_first(3)", sample().depth_first(3), vec![3]);
}

fn test_do_not_walk_in_circles() {
    let g = directed(3, &[(0, 1), (1, 2), (2, 0)]);
    check_equal("g.depth_first(0)", g.depth_first(0), vec![0, 1, 2]);
    check_equal("g.depth_first(1)", g.depth_first(1), vec![1, 2, 0]);
}

fn test_edges_in_both_directions() {
    let g = undirected(6, &[(0, 1), (0, 2), (1, 3), (4, 5)]);
    check_equal("g.depth_first(3)", g.depth_first(3), vec![3, 1, 0, 2]);
}

fn main() {
    run_tests![
        test_follow_a_single_way,
        test_go_into_the_depth_first,
        test_start_somewhere_else,
        test_do_not_walk_in_circles,
        test_edges_in_both_directions,
    ];
}
