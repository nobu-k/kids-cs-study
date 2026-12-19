def visible(versions: list[tuple[int, int]], snapshot: int) -> int | None:
    """Returns the newest value that was written at `snapshot` or before."""
    result = None
    #: begin
    for written, value in versions:
        if written <= snapshot:
            result = value
    #: end
    return result
