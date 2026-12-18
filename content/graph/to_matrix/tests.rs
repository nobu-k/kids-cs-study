fn test_matrix_of_one_edge() {
    let g = graph_with(&[&[], &[0]]);
    let expected = vec![vec![false, false], vec![true, false]];
    check_equal("g.to_matrix()", g.to_matrix(), expected);
}

fn test_matrix_without_edges() {
    let expected = vec![vec![false, false], vec![false, false]];
    check_equal("g.to_matrix()", Graph::new(2).to_matrix(), expected);
}

fn test_matrix_of_the_sample() {
    let table = sample().to_matrix();
    let edges = [(0, 1), (0, 2), (1, 3), (1, 4), (2, 4), (4, 3)];
    for a in 0..5 {
        for b in 0..5 {
            let what = format!("table[{a}][{b}]");
            check_equal(&what, table[a][b], edges.contains(&(a, b)));
        }
    }
}

fn main() {
    run_tests![
        test_matrix_of_one_edge,
        test_matrix_without_edges,
        test_matrix_of_the_sample,
    ];
}
