def count_interrupts(times: list[int], wait: int) -> int:
    """Returns how many interrupts are necessary for all packets."""
    count = 0
    end = 0
    #: begin
    for time in times:
        if count == 0 or time >= end:
            count += 1
            end = time + wait
    #: end
    return count
