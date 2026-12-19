def page_faults(pages: list[int], room: int) -> int:
    """Returns how many pages have to be loaded, with room for `room` pages."""
    frames = []
    faults = 0
    #: begin
    for page in pages:
        if page in frames:
            frames.remove(page)
        else:
            faults += 1
            if len(frames) == room:
                frames.pop(0)
        frames.append(page)
    #: end
    return faults
