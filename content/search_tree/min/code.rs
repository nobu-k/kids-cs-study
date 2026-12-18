impl<T: Ord> SearchTree<T> {
    /// Returns the smallest element, or `None` if the tree is empty.
    pub fn min(&self) -> Option<&T> {
        //: begin
        let mut node = self.root.as_ref()?;
        while let Some(left) = &node.left {
            node = left;
        }
        Some(&node.value)
        //: end
    }
}
