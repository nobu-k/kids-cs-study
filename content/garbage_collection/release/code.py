def release(memory, counts, number):
    """One reference to the object has disappeared."""
    #: begin
    counts[number] -= 1
    if counts[number] == 0:
        for other in memory.pop(number):
            release(memory, counts, other)
    #: end
