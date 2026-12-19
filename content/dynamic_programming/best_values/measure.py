def items_for(count: int) -> list[tuple[int, int]]:
    return [(1 + i * 7 % 13, 1 + i * 11 % 17) for i in range(count)]


def best_by_trying(items: list[tuple[int, int]], capacity: int) -> int:
    """Tries all combinations of the items."""
    if not items:
        return 0
    weight, value = items[0]
    best = best_by_trying(items[1:], capacity)
    if weight <= capacity:
        best = max(best, value + best_by_trying(items[1:], capacity - weight))
    return best


def measure_all() -> None:
    cases = {
        "table": lambda count: time_of(lambda: best_values(items_for(count), 60)),
        "all combinations": lambda count: time_of(lambda: best_by_trying(items_for(count), 60)),
    }
    measure("Packing n items into a knapsack with capacity 60", "n", [2, 5, 8, 11, 13, 15, 16, 17], cases)
