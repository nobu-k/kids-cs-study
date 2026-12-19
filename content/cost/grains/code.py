def grains(field: int) -> int:
    """Returns how many grains belong to a field. The fields are counted from 1."""
    if field == 1:
        return 1
    #: bug
    return grains(field - 1) + grains(field - 1)
    #: begin
    before = grains(field - 1)
    return before + before
    #: end
