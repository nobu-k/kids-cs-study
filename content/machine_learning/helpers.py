# Functions used by the tests.
from collections.abc import Callable


#: include ../shared/check_close.py


#: include ../shared/random_numbers.py


SIZE = 48


def clouds(seed: int, count: int = 30, size: int = 40) -> list[Example]:
    """Two clouds of examples that overlap a little."""
    result = []
    for label, cx, cy in (("r", 16, 18), ("b", 32, 30)):
        numbers = random_numbers(4 * count, size, seed)
        seed += 1
        for i in range(0, 4 * count, 4):
            x = cx + (numbers[i] + numbers[i + 1]) / 2 - size / 2
            y = cy + (numbers[i + 2] + numbers[i + 3]) / 2 - size / 2
            result.append(Example(min(max(x, 0), SIZE - 1), min(max(y, 0), SIZE - 1), label))
    return result


def show_map(caption: str, examples: list[Example], answer: Callable[[float, float], str]) -> None:
    """Shows the answer for each cell, and the examples."""
    rows = [["o" if answer(x, y) == "r" else "c" for x in range(SIZE)] for y in range(SIZE)]
    for example in examples:
        rows[int(example.y)][int(example.x)] = example.label
    show_picture(caption, rows)
