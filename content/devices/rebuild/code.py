def rebuild(disks: list[list[int] | None]) -> list[int]:
    """Returns the content of the only disk that is None."""
    #: begin
    working = [disk for disk in disks if disk is not None]
    result = [0] * len(working[0])
    for disk in working:
        result = [a ^ b for a, b in zip(result, disk)]
    return result
    #: end
