def end_process(parents, process):
    """Returns the parents after a process has ended. 1 adopts its children."""
    #: begin
    return {
        child: 1 if parent == process else parent
        for child, parent in parents.items()
        if child != process
    }
    #: end
