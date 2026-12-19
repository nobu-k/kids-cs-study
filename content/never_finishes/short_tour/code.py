from itertools import permutations
from math import hypot


def distance(a: tuple[int, int], b: tuple[int, int]) -> float:
    return hypot(a[0] - b[0], a[1] - b[1])


def tour_length(places: list[tuple[int, int]], order: list[int]) -> float:
    """Returns the length of a tour, including the way back to its beginning."""
    return sum(distance(places[order[i - 1]], places[order[i]]) for i in range(len(order)))


def short_tour(places: list[tuple[int, int]]) -> list[int]:
    """Returns the numbers of all places in the order of a short tour, beginning with 0."""
    #: bug
    best = list(range(len(places)))
    for others in permutations(range(1, len(places))):
        order = [0, *others]
        if tour_length(places, order) < tour_length(places, best):
            best = order
    return best
    #: begin
    order = [0]
    left = set(range(1, len(places)))
    while left:
        here = places[order[-1]]
        nearest = min(left, key=lambda i: distance(here, places[i]))
        order.append(nearest)
        left.remove(nearest)
    return order
    #: end
