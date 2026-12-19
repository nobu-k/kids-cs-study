def build_tree(counts):
    """Returns the tree for letters that occur as often as `counts` says."""
    #: begin
    heap = MinHeap()
    for letter in sorted(counts):
        heap.push((counts[letter], len(heap), Leaf(letter)))
    number = len(heap)
    while len(heap) > 1:
        left_count, _, left = heap.pop()
        right_count, _, right = heap.pop()
        heap.push((left_count + right_count, number, Branch(left, right)))
        number += 1
    return heap.pop()[2]
    #: end
