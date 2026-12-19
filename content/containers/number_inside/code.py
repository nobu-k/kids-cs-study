def number_inside(processes: list[tuple[int, str]], wanted: int) -> int:
    """Returns the number that a process has inside of its container."""
    #: begin
    container = dict(processes)[wanted]
    inside = [number for number, name in processes if name == container]
    return inside.index(wanted) + 1
    #: end
