import time


def check_fast(what, action):
    """Checks that `action` takes less than a second."""
    start = time.perf_counter()
    action()
    seconds = time.perf_counter() - start
    if seconds > 1:
        raise CheckFailed(f"{what} takes {seconds:.1f} seconds.\n  There is a way that takes only a moment.")


def scrambled(count):
    """Returns the numbers from 0 up to `count` - 1 in an order that looks random."""
    return [(i * 7919 + 4242) % count for i in range(count)]
