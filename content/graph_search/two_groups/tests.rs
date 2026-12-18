#[track_caller]
fn check_possible(graph: &Graph) {
    let Some(groups) = graph.two_groups() else {
        panic!("g.two_groups(): expected a list of groups, got None");
    };
    check_equal(
        "the number of nodes with a group",
        groups.len(),
        graph.len(),
    );
    for node in 0..graph.len() {
        if groups[node] > 1 {
            panic!("the group of {node}: expected 0 or 1, got {}", groups[node]);
        }
        for &neighbor in &graph.neighbors[node] {
            if groups[node] == groups[neighbor] {
                panic!("the neighbors {node} and {neighbor} are in the same group");
            }
        }
    }
}

fn test_two_neighbors() {
    check_possible(&undirected(2, &[(0, 1)]));
}

fn test_a_circle_with_an_even_length() {
    check_possible(&undirected(4, &[(0, 1), (1, 2), (2, 3), (3, 0)]));
}

fn test_a_circle_with_an_odd_length() {
    let g = undirected(3, &[(0, 1), (1, 2), (2, 0)]);
    check_equal("g.two_groups()", g.two_groups(), None);
    let g = undirected(6, &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 1)]);
    check_equal("g.two_groups()", g.two_groups(), None);
}

fn test_several_components() {
    check_possible(&undirected(7, &[(0, 1), (2, 3), (3, 4), (6, 5)]));
}

fn test_a_problem_in_a_later_component() {
    let g = undirected(5, &[(0, 1), (2, 3), (3, 4), (4, 2)]);
    check_equal("g.two_groups()", g.two_groups(), None);
}

fn test_a_tree() {
    let edges = [(0, 1), (0, 2), (1, 3), (1, 4), (2, 5), (2, 6)];
    check_possible(&undirected(7, &edges));
}

fn main() {
    run_tests![
        test_two_neighbors,
        test_a_circle_with_an_even_length,
        test_a_circle_with_an_odd_length,
        test_several_components,
        test_a_problem_in_a_later_component,
        test_a_tree,
    ];
}
