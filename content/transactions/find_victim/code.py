def find_victim(waits: dict[int, int]) -> int | None:
    """Returns the youngest transaction in a circle of waiting ones, or None."""
    #: begin
    in_circle = []
    for start in waits:
        current = waits[start]
        for _ in waits:
            if current in waits and current != start:
                current = waits[current]
        if current == start:
            in_circle.append(start)
    return max(in_circle, default=None)
    #: end
