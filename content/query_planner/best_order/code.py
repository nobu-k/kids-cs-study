def best_order(sizes: list[int], shrink: list[list[int]]) -> list[int]:
    """Returns the order in which joining the tables costs the least."""
    #: begin
    orders = permutations(range(len(sizes)))
    return list(min(orders, key=lambda order: order_cost(sizes, shrink, order)))
    #: end
