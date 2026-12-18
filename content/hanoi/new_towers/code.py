def new_towers(count):
    """Returns three towers. The first one has the disks `count`, ..., 2, 1."""
    #: begin
    return [list(range(count, 0, -1)), [], []]
    #: end
