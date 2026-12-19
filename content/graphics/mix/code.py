def mix(first: float, second: float, part: float) -> float:
    """Returns the number that is `part` of the way from `first` to `second`."""
    #: begin
    return first + (second - first) * part
    #: end
