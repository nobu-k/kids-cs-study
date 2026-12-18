/// Creates a graph whose edges have a direction.
fn directed(node_count: usize, edges: &[(usize, usize)]) -> Graph {
    let mut graph = Graph::new(node_count);
    for &(source, target) in edges {
        graph.add_edge(source, target);
    }
    graph
}

/// Creates a graph whose edges lead in both directions.
fn undirected(node_count: usize, edges: &[(usize, usize)]) -> Graph {
    let mut graph = Graph::new(node_count);
    for &(a, b) in edges {
        graph.connect(a, b);
    }
    graph
}

/// Creates the graph from the description of depth_first.
fn sample() -> Graph {
    directed(5, &[(0, 1), (0, 2), (1, 3), (1, 4), (2, 4), (4, 3)])
}
