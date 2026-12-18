//: include ../shared/settings.rs

//: baseline As in the topic Graph: neighbors, new(node_count), len(), add_edge, connect
use std::collections::VecDeque;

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

    /// Adds an edge that leads from `source` to `target`.
    pub fn add_edge(&mut self, source: usize, target: usize) {
        self.neighbors[source].push(target);
    }

    /// Adds edges between `a` and `b` in both directions.
    pub fn connect(&mut self, a: usize, b: usize) {
        self.add_edge(a, b);
        self.add_edge(b, a);
    }
}

//: sections
