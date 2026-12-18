//: include ../shared/settings.rs

//: provided MinHeap: push(item), pop(), len(), as in the topic Binary heap
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Hands out the smallest item first.
struct MinHeap<T> {
    items: BinaryHeap<Reverse<T>>,
}

impl<T: Ord> MinHeap<T> {
    fn new() -> Self {
        MinHeap {
            items: BinaryHeap::new(),
        }
    }

    fn len(&self) -> usize {
        self.items.len()
    }

    /// Adds `item`.
    fn push(&mut self, item: T) {
        self.items.push(Reverse(item));
    }

    /// Removes the smallest item and returns it, or `None` if there is none.
    fn pop(&mut self) -> Option<T> {
        self.items.pop().map(|Reverse(item)| item)
    }
}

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
