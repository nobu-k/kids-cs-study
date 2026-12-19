def random_numbers(count, limit, seed=1):
    """Returns numbers from 0 to limit - 1 that look random, but are always the same."""
    result = []
    for _ in range(count):
        seed = seed * 1103515245 + 12345 & 0x7FFFFFFF
        result.append((seed >> 12) % limit)
    return result
