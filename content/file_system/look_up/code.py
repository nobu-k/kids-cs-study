def look_up(folders: dict[int, dict[str, int]], path: str) -> int | None:
    """Returns the number of the file with this path, or None."""
    #: begin
    number = 0
    for name in path.split("/"):
        if name != "":
            number = folders.get(number, {}).get(name)
    return number
    #: end
