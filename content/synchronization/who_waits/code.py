def who_waits(events: list[tuple[str, str]], places: int) -> tuple[list[str], list[str]]:
    """Returns who is inside, and who is waiting, after all events."""
    inside = []
    waiting = []
    for action, name in events:
        #: bug
        pass
        #: begin
        if action == "leave":
            inside.remove(name)
        else:
            waiting.append(name)
        if waiting and len(inside) < places:
            inside.append(waiting.pop(0))
        #: end
    return inside, waiting
