def count_waits(order: list[int], capacity: int) -> list[int]:
    """Returns how often the producer and the consumer had to wait."""
    waits = [0, 0]
    #: begin
    size = 0
    for thread in order:
        if thread == 0 and size < capacity:
            size += 1
        elif thread == 1 and size > 0:
            size -= 1
        else:
            waits[thread] += 1
    #: end
    return waits
