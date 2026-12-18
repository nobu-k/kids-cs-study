# Functions used by the tests.
def map_of(pairs, buckets=4):
    """Creates a map with the given number of buckets and (key, value) pairs."""
    result = HashMap()
    result._buckets = [[] for _ in range(buckets)]
    for key, value in pairs:
        result._buckets[result._bucket_index(key)].append(Entry(key, value))
        result._length += 1
    return result


def entries(hash_map):
    """Returns all entries as (key, value) pairs, sorted by key."""
    pairs = [(entry.key, entry.value) for bucket in hash_map._buckets for entry in bucket]
    return sorted(pairs)


def check_buckets(hash_map):
    """Checks that every entry is in the bucket in which its key belongs."""
    for i, bucket in enumerate(hash_map._buckets):
        for entry in bucket:
            check_equal(f"the bucket of {entry.key!r}", i, hash_map._bucket_index(entry.key))
