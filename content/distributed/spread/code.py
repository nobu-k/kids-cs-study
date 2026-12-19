def spread(informed: set[int], calls: list[int]) -> set[int]:
    """Returns the computers that know the news after one round."""
    #: begin
    return informed | {calls[computer] for computer in informed}
    #: end
