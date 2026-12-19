def shortest_first(durations):
    """Returns the numbers of the programs, the one with the shortest duration first."""
    #: begin
    return sorted(range(len(durations)), key=lambda program: durations[program])
    #: end
