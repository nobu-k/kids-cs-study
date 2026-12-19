def may_commit(began, writes, commits):
    """Returns whether nobody else has written these items since the beginning."""
    #: begin
    return not any(time > began and item in writes for time, item in commits)
    #: end
