impl<T: Ord + Clone> BalancedTree<T> {
    /// Creates a tree from different elements in ascending order.
    pub fn from_sorted(values: &[T]) -> Self {
        BalancedTree {
            root: Self::build(values),
        }
    }

    /// Creates a tree from the given elements, of which there may be none.
    fn build(values: &[T]) -> Link<T> {
        //: begin
        if values.is_empty() {
            return None;
        }
        let middle = values.len() / 2;
        let mut node = Box::new(Node {
            value: values[middle].clone(),
            left: Self::build(&values[..middle]),
            right: Self::build(&values[middle + 1..]),
            height: 1,
        });
        Self::update_height(&mut node);
        Some(node)
        //: end
    }
}
