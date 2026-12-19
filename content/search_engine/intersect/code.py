def intersect(first: list[int], second: list[int]) -> list[int]:
    """Returns the numbers that are in both sorted lists."""
    both = []
    i = j = 0
    while i < len(first) and j < len(second):
        #: bug
        # TODO: compare first[i] and second[j], and move on
        break
        #: begin
        if first[i] == second[j]:
            both.append(first[i])
            i += 1
            j += 1
        elif first[i] < second[j]:
            i += 1
        else:
            j += 1
        #: end
    return both
