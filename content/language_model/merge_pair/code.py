def merge_pair(parts, first, second):
    """Returns the parts, with each pair of `first` and `second` joined."""
    #: begin
    result = []
    i = 0
    while i < len(parts):
        if parts[i : i + 2] == [first, second]:
            result.append(first + second)
            i += 2
        else:
            result.append(parts[i])
            i += 1
    return result
    #: end
