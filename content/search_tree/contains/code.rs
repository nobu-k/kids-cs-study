impl<T: Ord> SearchTree<T> {
    /// Returns whether `value` is in the tree.
    pub fn contains(&self, value: &T) -> bool {
        //: begin
        let mut link = &self.root;
        while let Some(node) = link {
            match value.cmp(&node.value) {
                Ordering::Less => link = &node.left,
                Ordering::Equal => return true,
                Ordering::Greater => link = &node.right,
            }
        }
        false
        //: end
    }
}
