def owner(computers, place):
    """Returns the place of the computer that stores what belongs to this place."""
    #: begin
    for computer in computers:
        if computer >= place:
            return computer
    return computers[0]
    #: end
