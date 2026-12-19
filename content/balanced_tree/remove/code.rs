impl<T: Ord> BalancedTree<T> {
    /// Removes `value`. Does nothing if it is not in the tree.
    pub fn remove(&mut self, value: &T) {
        self.root = Self::remove_from(self.root.take(), value);
    }

    /// Removes the element of `node` as in the chapter Search tree. The root of the
    /// result may need a rotation.
    fn remove_root(mut node: Box<Node<T>>) -> Link<T> {
        match (node.left.take(), node.right.take()) {
            (None, child) | (child, None) => child,
            (left, Some(right)) => {
                let (next, rest) = Self::take_min(right);
                node.value = next;
                node.left = left;
                node.right = rest;
                Some(node)
            }
        }
    }

    /// Removes `value` from a tree, which may be empty, and returns the changed
    /// tree, which is balanced.
    fn remove_from(link: Link<T>, value: &T) -> Link<T> {
        //: begin
        let mut node = link?;
        match value.cmp(&node.value) {
            Ordering::Less => node.left = Self::remove_from(node.left.take(), value),
            Ordering::Greater => node.right = Self::remove_from(node.right.take(), value),
            Ordering::Equal => node = Self::remove_root(node)?,
        }
        Some(Self::rebalance(node))
        //: end
    }
}
