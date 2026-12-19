from collections.abc import Callable


class ListCache:
    """A simple cache: a list of pairs, with the most recently used one at the beginning."""

    def __init__(self, capacity: int) -> None:
        self._capacity = capacity
        self._pairs: list[tuple[str, int]] = []

    def put(self, key: str, value: int) -> None:
        for i, pair in enumerate(self._pairs):
            if pair[0] == key:
                del self._pairs[i]
                break
        else:
            if len(self._pairs) == self._capacity:
                self._pairs.pop()
        self._pairs.insert(0, (key, value))


def fill(make_cache: Callable[[int], Cache | ListCache], capacity: int) -> float:
    cache = make_cache(capacity)
    keys = [str(number % (2 * capacity)) for number in random_numbers(2000)]

    def action() -> None:
        for key in keys:
            cache.put(key, 1)

    return time_of(action)


def measure_all() -> None:
    cases = {
        "hash map and linked list": lambda capacity: fill(Cache, capacity),
        "ordinary list": lambda capacity: fill(ListCache, capacity),
    }
    measure("Storing 2000 values in a cache with capacity n", "n", [50, 100, 200, 400, 600, 800], cases)
