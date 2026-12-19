# Functions used by the tests.
def cache_of(capacity: int, pairs: list[tuple[str, int]]) -> Cache:
    """Creates a cache without using its methods. The first pair is the most recently used one."""
    cache = Cache(capacity)
    for key, value in pairs:
        entry = Entry(key, value)
        cache._entries[key] = entry
        entry.previous, entry.next = cache._ends.previous, cache._ends
        entry.previous.next = entry
        entry.next.previous = entry
    return cache


def describe(cache: Cache) -> str:
    """Returns the entries as text, from the most to the least recently used one."""
    entries = []
    entry = cache._ends.next
    while entry is not cache._ends and len(entries) < 100:
        entries.append(entry)
        entry = entry.next
    backwards = []
    entry = cache._ends.previous
    while entry is not cache._ends and len(backwards) < 100:
        backwards.append(entry)
        entry = entry.previous
    if entries != backwards[::-1]:
        forward = " ".join(entry.key for entry in entries)
        back = " ".join(entry.key for entry in backwards)
        return f"different lists: {forward} forwards, but {back} backwards"
    return " ".join(f"{entry.key}={entry.value}" for entry in entries)
