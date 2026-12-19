def compact(
    slots: list[tuple[int, int] | None], page_size: int
) -> list[tuple[int, int] | None]:
    """Returns the slots after all rows have been pushed to the end of the page."""
    result = []
    end = page_size
    #: begin
    for slot in slots:
        if slot is None:
            result.append(None)
        else:
            _, length = slot
            end -= length
            result.append((end, length))
    #: end
    return result
