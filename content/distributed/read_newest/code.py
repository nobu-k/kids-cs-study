def read_newest(answers, written, computers):
    """Returns the newest value, or None if the answers may all be old."""
    #: begin
    if written + len(answers) <= computers:
        return None
    version, value = max(answers)
    return value
    #: end
