def best_with_item(previous, capacity, weight, value):
    """Returns the best value for `capacity` if there is one more item.

    `previous` has the best values without this item, for each capacity.
    """
    #: begin
    best = previous[capacity]
    if weight <= capacity:
        best = max(best, value + previous[capacity - weight])
    return best
    #: end
