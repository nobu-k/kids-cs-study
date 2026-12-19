#: include ../shared/check_fast.py
def scrambled(count: int) -> list[int]:
    """Returns the numbers from 0 up to `count` - 1 in an order that looks random."""
    return [(i * 7919 + 4242) % count for i in range(count)]
