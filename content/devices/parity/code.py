def parity(disks: list[list[int]]) -> list[int]:
    """Returns the content of the disk that protects the others."""
    result = [0] * len(disks[0])
    #: begin
    for disk in disks:
        for i, value in enumerate(disk):
            result[i] ^= value
    #: end
    return result
