def make_leaves(counts):
    """Returns a heap with an item (count, number, Leaf(letter)) for each letter."""
    #: begin
    heap = MinHeap()
    for letter in sorted(counts):
        heap.push((counts[letter], len(heap), Leaf(letter)))
    return heap
    #: end
