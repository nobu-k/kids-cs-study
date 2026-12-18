fn test_the_sample() {
    let expected = vec![
        vec![Some(0), Some(3), Some(1), Some(8)],
        vec![None, Some(0), None, Some(5)],
        vec![None, Some(2), Some(0), Some(7)],
        vec![None, None, None, Some(0)],
    ];
    check_equal("g.all_distances()", sample().all_distances(), expected);
}

fn test_several_stopovers() {
    // The only way from 0 to 1 leads through 3 and 2.
    let g = graph_of(4, &[(0, 3, 1), (3, 2, 1), (2, 1, 1)]);
    let expected = [0, 3, 2, 1].map(Some).to_vec();
    check_equal(
        "the distances from 0",
        g.all_distances()[0].clone(),
        expected,
    );
}

fn test_no_edges() {
    let expected = vec![vec![Some(0), None], vec![None, Some(0)]];
    check_equal("g.all_distances()", Graph::new(2).all_distances(), expected);
}

fn test_negative_weights() {
    let g = graph_of(3, &[(0, 1, 2), (0, 2, 3), (2, 1, -2)]);
    let expected = vec![
        vec![Some(0), Some(1), Some(3)],
        vec![None, Some(0), None],
        vec![None, Some(-2), Some(0)],
    ];
    check_equal("g.all_distances()", g.all_distances(), expected);
}

fn test_a_circle() {
    let edges = [(0, 1, 1), (1, 2, 1), (2, 3, 1), (3, 4, 1), (4, 0, 1)];
    let table = graph_of(5, &edges).all_distances();
    for a in 0..5 {
        for b in 0..5 {
            let expected = Some((b + 5 - a) % 5);
            let what = format!("table[{a}][{b}]");
            check_equal(&what, table[a as usize][b as usize], expected);
        }
    }
}

fn main() {
    run_tests![
        test_the_sample,
        test_several_stopovers,
        test_no_edges,
        test_negative_weights,
        test_a_circle,
    ];
}
