impl<T: Ord> SearchTree<T> {
    /// Adds `value`. Does nothing if it is in the tree already.
    pub fn insert(&mut self, value: T) {
        self.root = Self::insert_into(self.root.take(), value);
    }

    /// Adds `value` to a tree, which may be empty, and returns the changed tree.
    fn insert_into(link: Link<T>, value: T) -> Link<T> {
        //: begin
        let Some(mut node) = link else {
            return Some(Box::new(Node {
                value,
                left: None,
                right: None,
            }));
        };
        match value.cmp(&node.value) {
            Ordering::Less => node.left = Self::insert_into(node.left.take(), value),
            Ordering::Equal => {}
            Ordering::Greater => node.right = Self::insert_into(node.right.take(), value),
        }
        Some(node)
        //: end
    }
}
