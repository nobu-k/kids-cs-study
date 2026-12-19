def remove_name(counts: dict[int, int], file: int) -> dict[int, int]:
    """Returns the counts after a name is gone. Files without names disappear."""
    counts = dict(counts)
    #: begin
    counts[file] -= 1
    if counts[file] == 0:
        del counts[file]
    #: end
    return counts
