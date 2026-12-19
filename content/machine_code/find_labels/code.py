def find_labels(lines):
    """Returns a dict with the position of each label."""
    #: begin
    labels = {}
    position = 0
    for line in lines:
        if line.endswith(":"):
            labels[line[:-1]] = position
        else:
            position += 1
    return labels
    #: end
