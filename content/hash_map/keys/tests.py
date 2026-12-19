def check_keys(hash_map: HashMap, expected: list[str]) -> None:
    keys = hash_map.keys()
    if keys is None:
        raise CheckFailed("m.keys(): expected a list, got None")
    check_equal("the keys (sorted by the test)", sorted(keys), expected)


def test_keys_in_different_buckets():
    check_keys(map_of([("cat", 7), ("ant", 5), ("dog", 1)]), ["ant", "cat", "dog"])


def test_keys_in_the_same_bucket():
    check_keys(map_of([("cat", 7), ("ant", 5)], buckets=1), ["ant", "cat"])


def test_keys_of_an_empty_map():
    check_keys(HashMap(), [])


def test_keys_when_most_buckets_are_empty():
    check_keys(map_of([("cat", 7), ("ant", 5)], buckets=64), ["ant", "cat"])
