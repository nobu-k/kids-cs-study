def spanning_tree(node_count, edges):
    """Returns the cheapest edges (price, a, b) that connect all nodes."""
    #: begin
    parents = list(range(node_count))
    return [(price, a, b) for price, a, b in sorted(edges) if union(parents, a, b)]
    #: end
