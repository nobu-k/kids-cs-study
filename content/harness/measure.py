# The code below measures the times. The page draws a chart from the lines that
# begin with "@".
import random
import time
from collections.abc import Callable


def time_of(action: Callable[[], object]) -> float:
    """Calls `action` and returns how many seconds that takes."""
    start = time.perf_counter()
    action()
    return time.perf_counter() - start


def random_numbers(count: int) -> list[int]:
    """Returns `count` numbers. They look random, but are the same each time."""
    generator = random.Random(count)
    return [generator.randrange(1000000) for _ in range(count)]


def measure(
    title: str, x_label: str, sizes: list[int], cases: dict[str, Callable[[int], float]]
) -> None:
    """Measures each of the `cases` with each of the `sizes`.

    `cases` is a dict with a name and a function. The function gets the size and
    returns how many seconds it has measured. The page also estimates the times for
    much larger sizes, unless the program has printed "@bounded" before.
    """
    print(f"@chart\t{title}\t{x_label}")
    for name, case in cases.items():
        for size in sizes:
            # Other programs can disturb the measurement, so take the best of three.
            milliseconds = 1000 * min(case(size) for _ in range(3))
            print(f"@point\t{name}\t{size}\t{milliseconds:.4f}", flush=True)
            if milliseconds > 300 and size != sizes[-1]:
                print(f"{name}: stopped at {size}, because more would take too long.")
                break


measure_all()
