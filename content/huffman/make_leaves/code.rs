/// Returns a heap with an item (count, number, Tree::Leaf(letter)) for each letter.
fn make_leaves(counts: &HashMap<char, usize>) -> MinHeap<(usize, usize, Tree)> {
    //: begin
    let mut letters: Vec<char> = counts.keys().copied().collect();
    letters.sort();
    let mut heap = MinHeap::new();
    for letter in letters {
        heap.push((counts[&letter], heap.len(), Tree::Leaf(letter)));
    }
    heap
    //: end
}
