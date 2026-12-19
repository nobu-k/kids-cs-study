def spread(informed, calls):
    """Returns the computers that know the news after one round."""
    #: begin
    return informed | {calls[computer] for computer in informed}
    #: end
