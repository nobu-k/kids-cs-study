def count_misses(pages, slots):
    """Returns how many translations are not in the cache."""
    cache = [None] * slots
    misses = 0
    #: begin
    for page in pages:
        slot = page % slots
        if cache[slot] != page:
            cache[slot] = page
            misses += 1
    #: end
    return misses
