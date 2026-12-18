impl<T: Ord> BalancedTree<T> {
    /// Removes the smallest element and returns it. Returns `None` if the tree is
    /// empty.
    pub fn remove_min(&mut self) -> Option<T> {
        let root = self.root.take()?;
        let (value, rest) = Self::take_min(root);
        self.root = rest;
        Some(value)
    }

    /// Removes the smallest element of the tree below `node`. Returns the element
    /// and the remaining tree, which is balanced.
    fn take_min(mut node: Box<Node<T>>) -> (T, Link<T>) {
        //: begin
        match node.left.take() {
            None => (node.value, node.right),
            Some(left) => {
                let (value, rest) = Self::take_min(left);
                node.left = rest;
                (value, Some(Self::rebalance(node)))
            }
        }
        //: end
    }
}
