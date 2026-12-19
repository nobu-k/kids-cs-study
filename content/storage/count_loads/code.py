def count_loads(pages: list[int], room: int) -> int:
    """Returns how many pages are loaded, when the newest page is dropped."""
    kept = []
    loads = 0
    #: begin
    for page in pages:
        if page not in kept:
            loads += 1
            if len(kept) == room:
                kept.pop()
            kept.append(page)
    #: end
    return loads
