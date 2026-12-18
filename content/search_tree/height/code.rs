impl<T: Ord> SearchTree<T> {
    /// Returns the number of levels.
    pub fn height(&self) -> usize {
        Self::height_of(&self.root)
    }

    /// Returns the height of a tree, which may be empty.
    fn height_of(link: &Link<T>) -> usize {
        //: begin
        match link {
            None => 0,
            Some(node) => {
                let left = Self::height_of(&node.left);
                let right = Self::height_of(&node.right);
                1 + left.max(right)
            }
        }
        //: end
    }
}
