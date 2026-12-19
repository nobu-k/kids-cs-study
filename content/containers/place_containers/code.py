def place_containers(needs: list[int], rooms: list[int]) -> list[int | None]:
    """Returns the index of a computer for each container, or None."""
    rooms = list(rooms)
    places = []
    #: begin
    for need in needs:
        fitting = [i for i, room in enumerate(rooms) if room >= need]
        places.append(fitting[0] if fitting else None)
        if fitting:
            rooms[fitting[0]] -= need
    #: end
    return places
