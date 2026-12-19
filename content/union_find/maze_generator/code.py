from collections.abc import Callable
from typing import Any


def shuffle(things: list[Any], roll: Callable[[int], int]) -> None:
    """Brings the elements of the list into a random order."""
    #: begin
    for last in range(len(things) - 1, 0, -1):
        drawn = roll(last + 1)
        things[last], things[drawn] = things[drawn], things[last]
    #: end
