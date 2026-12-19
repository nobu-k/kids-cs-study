def find_place(slots: list[tuple[int, int]], length: int, page_size: int) -> int | None:
    """Returns the start of a new row on the page, or None if there is no room."""
    #: begin
    end = min((start for start, _ in slots), default=page_size)
    start = end - length
    if start < 4 * (len(slots) + 1):
        return None
    return start
    #: end
