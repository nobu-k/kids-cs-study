import time

COUNT = 2000


def milliseconds(method, numbers):
    """Returns how long the method takes for a copy of the numbers."""
    #: begin
    copy = list(numbers)
    start = time.perf_counter()
    method(copy)
    return 1000 * (time.perf_counter() - start)
    #: end
