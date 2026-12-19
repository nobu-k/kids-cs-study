def check_hash(key: str, expected: int) -> None:
    check_equal(f"the hash of {key!r}", HashMap()._hash(key), expected)


def test_hash_of_one_byte():
    check_hash("a", 97)


def test_hash_of_several_bytes():
    check_hash("cat", 98262)


def test_the_order_of_the_bytes_matters():
    check_hash("ab", 3105)
    check_hash("ba", 3135)


def test_hash_of_an_empty_text():
    check_hash("", 0)


def test_hash_of_a_long_text():
    check_hash("a hash map finds its keys quickly", 16341252093797124579)


def test_hashes_are_spread_over_the_buckets():
    m = HashMap()
    counts = [0] * 4
    for i in range(100):
        counts[m._bucket_index(f"key {i}")] += 1
    if min(counts) < 10:
        raise CheckFailed(f"the numbers of keys in the buckets are very uneven: {counts}")
