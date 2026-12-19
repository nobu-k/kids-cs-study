def compact(slots, page_size):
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
