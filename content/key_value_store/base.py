#: provided positions_of: three bits for a key, for the Bloom filter
def positions_of(key: str, size: int) -> list[int]:
    """Returns three positions below `size` that always belong to this key."""
    number = 7
    for letter in key:
        number = (number * 31 + ord(letter)) % 1000003
    return [number % size, (number // 7) % size, (number // 59) % size]


#: sections
