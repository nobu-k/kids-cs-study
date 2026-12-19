def sparse_index(keys, step):
    """Returns every step-th key with its position."""
    #: begin
    return [(keys[position], position) for position in range(0, len(keys), step)]
    #: end
