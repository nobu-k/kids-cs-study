def keys_for(count: int) -> list[str]:
    return [f"key{number}" for number in range(count)]


def with_hash_map(count: int) -> float:
    map = HashMap()
    keys = keys_for(count)
    for key in keys:
        map.insert(key, 1)
    wanted = [keys[number % count] for number in random_numbers(100)]
    return time_of(lambda: [map.get(key) for key in wanted])


def with_list(count: int) -> float:
    """Compares the key with one entry after the other."""
    keys = keys_for(count)
    entries = [(key, 1) for key in keys]
    wanted = [keys[number % count] for number in random_numbers(100)]

    def get(wanted_key: str) -> int:
        for key, value in entries:
            if key == wanted_key:
                return value

    return time_of(lambda: [get(key) for key in wanted])


def measure_all() -> None:
    cases = {"hash map": with_hash_map, "list of entries": with_list}
    measure("Looking up 100 keys in a map with n entries", "n", [100, 250, 500, 1000, 2000], cases)
