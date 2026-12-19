#: provided Import: permutations, with all orders of a list
from itertools import permutations


#: provided order_cost: the rows between the joins
def order_cost(sizes: list[int], shrink: list[list[int]], order: tuple[int, ...]) -> int:
    """Returns how many rows there are after all joins in this order together."""
    rows = sizes[order[0]]
    cost = 0
    for i in range(1, len(order)):
        rows *= sizes[order[i]]
        for other in order[:i]:
            rows //= shrink[order[i]][other]
        cost += rows
    return cost


#: sections
