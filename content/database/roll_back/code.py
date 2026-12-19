def roll_back(data: dict[str, int], changes: list[tuple[str, int | None]]) -> None:
    """Undoes the changes: pairs of a key and its old value."""
    #: begin
    for key, old in reversed(changes):
        if old is None:
            del data[key]
        else:
            data[key] = old
    #: end
