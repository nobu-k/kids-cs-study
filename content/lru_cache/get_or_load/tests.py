def check(capacity: int, keys: list[str], expected_loads: list[str]) -> None:
    """Asks for the length of each key, and compares for which ones it had to be calculated."""
    cache = Cache(capacity)
    loads = []

    def load(key: str) -> int:
        loads.append(key)
        return len(key)

    for key in keys:
        check_equal(f"get_or_load({key!r}, len)", cache.get_or_load(key, load), len(key))
    check_equal(f"the keys loaded when asking for {keys} with capacity {capacity}", loads, expected_loads)


def test_the_second_time():
    check(2, ["cat", "cat"], ["cat"])


def test_different_keys():
    check(2, ["cat", "mouse", "cat", "mouse"], ["cat", "mouse"])


def test_a_forgotten_key_is_loaded_again():
    check(2, ["cat", "mouse", "horse", "cat"], ["cat", "mouse", "horse", "cat"])


def test_a_recently_used_key_is_not_forgotten():
    check(2, ["cat", "mouse", "cat", "horse", "cat"], ["cat", "mouse", "horse"])
