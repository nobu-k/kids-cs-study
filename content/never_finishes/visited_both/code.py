def visited_both(first, second):
    """Returns how many numbers are in both lists."""
    #: bug
    count = 0
    for visitor in first:
        if visitor in second:
            count += 1
    return count
    #: begin
    known = set(second)
    count = 0
    for visitor in first:
        if visitor in known:
            count += 1
    return count
    #: end
