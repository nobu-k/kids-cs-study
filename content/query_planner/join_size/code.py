def join_size(left: int, right: int, left_values: int, right_values: int) -> int:
    """Estimates the rows of a join from the rows and different values of both sides."""
    #: begin
    return left * right // max(left_values, right_values)
    #: end
