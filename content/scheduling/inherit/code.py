def inherit(priorities, waits_for):
    """Returns the priorities after all waiting tasks have passed on theirs."""
    result = list(priorities)
    #: begin
    for _ in priorities:
        for task, holder in enumerate(waits_for):
            if holder is not None:
                result[holder] = max(result[holder], result[task])
    #: end
    return result
