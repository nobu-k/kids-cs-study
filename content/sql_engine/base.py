#: baseline Table: columns and rows
from typing import NamedTuple

# Something in a table: a number or a text.
type Value = int | str


# The names of the columns, and the rows. Each row has a value for each column.
class Table(NamedTuple):
    columns: list[str]
    rows: list[list[Value]]


#: provided is_word: letters, digits and _
def is_word(letter: str) -> bool:
    """Returns whether the letter can be part of a name or a number."""
    return letter.isalnum() or letter == "_"


#: sections
