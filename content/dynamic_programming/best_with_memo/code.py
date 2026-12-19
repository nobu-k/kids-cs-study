def best_with_memo(
    items: list[tuple[int, int]], count: int, capacity: int, memo: dict[tuple[int, int], int]
) -> int:
    """Returns the best value of the first `count` items for `capacity`.

    `memo` has the answers that are known already. The keys are pairs (count, capacity).
    """
    #: begin
    if count == 0:
        return 0
    if (count, capacity) in memo:
        return memo[count, capacity]
    weight, value = items[count - 1]
    best = best_with_memo(items, count - 1, capacity, memo)
    if weight <= capacity:
        best = max(best, value + best_with_memo(items, count - 1, capacity - weight, memo))
    memo[count, capacity] = best
    return best
    #: end
