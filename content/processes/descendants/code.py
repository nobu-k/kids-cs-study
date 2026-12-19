def descendants(parents: dict[int, int], process: int) -> list[int]:
    """Returns the process and all processes that were started below it."""
    family = [process]
    #: begin
    for child, parent in sorted(parents.items()):
        if parent in family:
            family.append(child)
    #: end
    return family
