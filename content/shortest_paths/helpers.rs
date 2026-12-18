/// Creates a graph from edges of the form (source, target, weight).
fn graph_of(node_count: usize, edges: &[(usize, usize, i64)]) -> Graph {
    let mut graph = Graph::new(node_count);
    for &(source, target, weight) in edges {
        graph.add_edge(source, target, weight);
    }
    graph
}

/// Creates the graph from the description of path_length.
fn sample() -> Graph {
    graph_of(4, &[(0, 1, 4), (0, 2, 1), (2, 1, 2), (1, 3, 5), (2, 3, 8)])
}

/// Creates a graph with 60 nodes, and edges with different weights.
fn many_roads() -> Graph {
    let mut graph = Graph::new(60);
    for a in 0..60 {
        for step in [1, 7, 11, 23] {
            let weight = 1 + (a * 31 + step * 17) % 50;
            graph.add_edge(a, (a + step) % 60, weight as i64);
        }
    }
    graph
}

/// Calculates the distances in a slow, but simple way, to compare with.
fn distances_by_trying(graph: &Graph, start: usize) -> Vec<Option<i64>> {
    let mut best = vec![None; graph.len()];
    best[start] = Some(0);
    let mut changed = true;
    while changed {
        changed = false;
        for source in 0..graph.len() {
            for edge in &graph.edges[source] {
                let Some(distance) = best[source] else {
                    continue;
                };
                let candidate = distance + edge.weight;
                if best[edge.target].is_none_or(|old| candidate < old) {
                    best[edge.target] = Some(candidate);
                    changed = true;
                }
            }
        }
    }
    best
}
