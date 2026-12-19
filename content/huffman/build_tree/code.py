def build_tree(counts: dict[str, int]) -> Branch:
    """Returns the tree for letters that occur as often as `counts` says."""
    heap = make_leaves(counts)
    #: begin
    number = len(heap)
    while len(heap) > 1:
        left_count, _, left = heap.pop()
        right_count, _, right = heap.pop()
        heap.push((left_count + right_count, number, Branch(left, right)))
        number += 1
    return heap.pop()[2]
    #: end
