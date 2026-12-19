def join_size(left, right, left_values, right_values):
    """Estimates the rows of a join from the rows and different values of both sides."""
    #: begin
    return left * right // max(left_values, right_values)
    #: end
