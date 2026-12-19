def check_disk(used: list[bool], files: list[list[int]]) -> tuple[list[int], list[int]]:
    """Returns the lost blocks, and those that belong to several files."""
    #: begin
    counts = [0] * len(used)
    for blocks in files:
        for block in blocks:
            counts[block] += 1
    lost = [b for b, count in enumerate(counts) if used[b] and count == 0]
    shared = [b for b, count in enumerate(counts) if count > 1]
    return lost, shared
    #: end
