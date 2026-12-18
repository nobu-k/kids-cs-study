//: include ../shared/settings.rs

//: include ../shared/min_heap.rs

//: baseline Edge, Graph with edges, new(node_count), len(), add_edge(source, target, weight)
/// An edge that leads to the node `target`.
struct Edge {
    target: usize,
    /// What it costs to use this edge, e.g. the length of a road.
    weight: i64,
}

/// Nodes, numbered from 0, and edges that have a weight.
pub struct Graph {
    /// For each node, a list of the edges that begin there.
    edges: Vec<Vec<Edge>>,
}

impl Graph {
    /// Creates a graph with the given number of nodes and without edges.
    pub fn new(node_count: usize) -> Self {
        Graph {
            edges: (0..node_count).map(|_| Vec::new()).collect(),
        }
    }

    /// Returns the number of nodes.
    pub fn len(&self) -> usize {
        self.edges.len()
    }

    /// Adds an edge that leads from `source` to `target`.
    pub fn add_edge(&mut self, source: usize, target: usize, weight: i64) {
        self.edges[source].push(Edge { target, weight });
    }
}

//: sections
