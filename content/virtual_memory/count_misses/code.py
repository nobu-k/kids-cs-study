def count_misses(pages: list[int], slots: int) -> int:
    """Returns how many translations are not in the cache."""
    cache: list[int | None] = [None] * slots
    misses = 0
    #: begin
    for page in pages:
        slot = page % slots
        if cache[slot] != page:
            cache[slot] = page
            misses += 1
    #: end
    return misses
