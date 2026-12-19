import time
from collections.abc import Callable


def check_fast(what: str, action: Callable[[], object]) -> None:
    """Checks that `action` takes less than a second."""
    start = time.perf_counter()
    action()
    seconds = time.perf_counter() - start
    if seconds > 1:
        raise CheckFailed(f"{what} takes {seconds:.1f} seconds.\n  There is a way that takes only a moment.")


