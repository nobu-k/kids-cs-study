#: baseline Example(x, y, label)
from collections import Counter
from typing import NamedTuple


# A point with its answer, e.g. the size and the weight of an animal, and what it is.
class Example(NamedTuple):
    x: float
    y: float
    label: str


#: sections
