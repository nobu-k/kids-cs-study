def end_process(parents: dict[int, int], process: int) -> dict[int, int]:
    """Returns the parents after a process has ended. 1 adopts its children."""
    #: begin
    return {
        child: 1 if parent == process else parent
        for child, parent in parents.items()
        if child != process
    }
    #: end
