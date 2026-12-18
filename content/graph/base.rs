//: include ../shared/settings.rs

//: baseline Field neighbors, Graph::new(node_count), g.len()
/// Nodes, numbered from 0, and edges that lead from one node to another.
pub struct Graph {
    /// For each node, a list of the nodes to which its edges lead.
    neighbors: Vec<Vec<usize>>,
}

impl Graph {
    /// Creates a graph with the given number of nodes and without edges.
    pub fn new(node_count: usize) -> Self {
        Graph {
            neighbors: vec![Vec::new(); node_count],
        }
    }

    /// Returns the number of nodes.
    pub fn len(&self) -> usize {
        self.neighbors.len()
    }
}

//: sections
