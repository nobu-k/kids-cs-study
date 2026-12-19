impl<T: Ord> SearchTree<T> {
    /// Removes `value`. Does nothing if it is not in the tree.
    pub fn remove(&mut self, value: &T) {
        self.root = Self::remove_from(self.root.take(), value);
    }

    /// Removes `value` from a tree, which may be empty, and returns the changed
    /// tree.
    fn remove_from(link: Link<T>, value: &T) -> Link<T> {
        //: begin
        let mut node = link?;
        match value.cmp(&node.value) {
            Ordering::Less => node.left = Self::remove_from(node.left.take(), value),
            Ordering::Greater => node.right = Self::remove_from(node.right.take(), value),
            Ordering::Equal => return Self::remove_root(node),
        }
        Some(node)
        //: end
    }
}
