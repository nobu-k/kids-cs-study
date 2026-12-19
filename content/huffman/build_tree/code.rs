/// Returns the tree for letters that occur as often as `counts` says.
fn build_tree(counts: &HashMap<char, usize>) -> Tree {
    let mut heap = make_leaves(counts);
    //: begin
    let mut number = heap.len();
    loop {
        let (left_count, _, left) = heap.pop().expect("there are at least two letters");
        let Some((right_count, _, right)) = heap.pop() else {
            return left;
        };
        let tree = Tree::Branch(Box::new(left), Box::new(right));
        heap.push((left_count + right_count, number, tree));
        number += 1;
    }
    //: end
}
