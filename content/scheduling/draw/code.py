def draw(tickets: list[int], number: int) -> int:
    """Returns the task that has the ticket with this number."""
    #: begin
    for task, count in enumerate(tickets):
        if number < count:
            return task
        number -= count
    #: end
