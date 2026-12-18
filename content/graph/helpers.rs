/// Creates a graph from the list of neighbors of each node.
fn graph_with(neighbors: &[&[usize]]) -> Graph {
    Graph {
        neighbors: neighbors.iter().map(|targets| targets.to_vec()).collect(),
    }
}

/// Creates the graph from the description of add_edge.
fn sample() -> Graph {
    graph_with(&[&[1, 2], &[3, 4], &[4], &[], &[3]])
}

/// Returns the neighbors of each node in ascending order.
fn sorted_neighbors(graph: &Graph) -> Vec<Vec<usize>> {
    let mut result = graph.neighbors.clone();
    result.iter_mut().for_each(|targets| targets.sort());
    result
}
