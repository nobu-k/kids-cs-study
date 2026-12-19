def all_orders(a: int, b: int) -> list[list[int]]:
    """Returns all orders of `a` steps of thread 0 and `b` steps of thread 1."""
    #: begin
    if a == 0 and b == 0:
        return [[]]
    result = []
    if a > 0:
        result += [[0] + rest for rest in all_orders(a - 1, b)]
    if b > 0:
        result += [[1] + rest for rest in all_orders(a, b - 1)]
    return result
    #: end
