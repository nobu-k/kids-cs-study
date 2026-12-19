def union_by_size(parents: list[int], sizes: list[int], a: int, b: int) -> bool:
    """Unites the groups of `a` and `b`, and attaches the smaller tree to the larger one."""
    #: begin
    root_a = find(parents, a)
    root_b = find(parents, b)
    if root_a == root_b:
        return False
    if sizes[root_a] < sizes[root_b]:
        root_a, root_b = root_b, root_a
    parents[root_b] = root_a
    sizes[root_a] += sizes[root_b]
    return True
    #: end
