from typing import Any


def check_close(what: str, actual: object, expected: object) -> None:
    """Like check_equal, but for numbers or lists of numbers that may be a tiny bit off."""

    def is_close(a: Any, b: Any) -> bool:
        if isinstance(b, (list, tuple)):
            return isinstance(a, (list, tuple)) and len(a) == len(b) and all(map(is_close, a, b))
        return isinstance(a, (int, float)) and abs(a - b) < 0.000001

    if not is_close(actual, expected):
        check_equal(what, actual, expected)
