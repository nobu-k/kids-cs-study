def mix(first, second, part):
    """Returns the number that is `part` of the way from `first` to `second`."""
    #: begin
    return first + (second - first) * part
    #: end
