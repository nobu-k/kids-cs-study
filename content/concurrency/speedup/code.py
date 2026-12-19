def speedup(serial, parallel, workers):
    """Returns how many times faster the program is with this many workers."""
    #: begin
    return (serial + parallel) / (serial + parallel / workers)
    #: end
