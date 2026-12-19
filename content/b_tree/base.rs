//: include ../shared/settings.rs

//: baseline Node: sorted keys, and the children between them
/// A node with more keys is split into two.
const MAX_KEYS: usize = 4;

/// A node with sorted keys. A leaf has no children, others have one more than keys.
#[derive(Debug, Clone, PartialEq)]
struct Node {
    keys: Vec<u32>,
    children: Vec<Node>,
}

impl Node {
    fn leaf(keys: &[u32]) -> Node {
        Node {
            keys: keys.to_vec(),
            children: Vec::new(),
        }
    }
}

//: sections
