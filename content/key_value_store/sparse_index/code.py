def sparse_index(keys: list[str], step: int) -> list[tuple[str, int]]:
    """Returns every step-th key with its position."""
    #: begin
    return [(keys[position], position) for position in range(0, len(keys), step)]
    #: end
