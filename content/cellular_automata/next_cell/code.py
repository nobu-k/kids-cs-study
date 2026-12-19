def next_cell(rule, left, middle, right):
    """Returns the cell below these three cells."""
    #: begin
    case = 4 * left + 2 * middle + right
    return rule >> case & 1
    #: end
