def merge_join(customers: list[int], orders: list[int]) -> list[tuple[int, int]]:
    """Returns pairs of positions with equal keys. A customer is there only once."""
    pairs = []
    i = j = 0
    while i < len(customers) and j < len(orders):
        #: bug
        # TODO: compare both keys
        break
        #: begin
        if customers[i] == orders[j]:
            pairs.append((i, j))
            j += 1
        elif customers[i] < orders[j]:
            i += 1
        else:
            j += 1
        #: end
    return pairs
