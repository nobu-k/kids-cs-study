def spanning_tree(
    node_count: int, edges: list[tuple[int, int, int]]
) -> list[tuple[int, int, int]]:
    """Returns the cheapest edges (price, a, b) that connect all nodes."""
    #: begin
    parents = list(range(node_count))
    return [(price, a, b) for price, a, b in sorted(edges) if union(parents, a, b)]
    #: end
