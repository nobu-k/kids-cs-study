def merge_holes(holes: list[tuple[int, int]]) -> list[tuple[int, int]]:
    """Returns the sorted holes, with neighbors merged into one."""
    #: begin
    result = []
    for start, length in holes:
        if result and sum(result[-1]) == start:
            last_start, last_length = result[-1]
            result[-1] = (last_start, last_length + length)
        else:
            result.append((start, length))
    return result
    #: end
