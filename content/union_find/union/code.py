def union(parents, a, b):
    """Unites the groups of `a` and `b`. Returns False if they are the same group."""
    #: begin
    root_a = find(parents, a)
    root_b = find(parents, b)
    if root_a == root_b:
        return False
    parents[root_b] = root_a
    return True
    #: end
