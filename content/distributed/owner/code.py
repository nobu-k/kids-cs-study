def owner(computers: list[int], place: int) -> int:
    """Returns the place of the computer that stores what belongs to this place."""
    #: begin
    for computer in computers:
        if computer >= place:
            return computer
    return computers[0]
    #: end
