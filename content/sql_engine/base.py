#: baseline Table: columns and rows
from collections import namedtuple

# The columns are a list of names. Each row is a list with a value for each column.
# A value is a number or a text.
Table = namedtuple("Table", "columns rows")


#: provided is_word: letters, digits and _
def is_word(letter):
    """Returns whether the letter can be part of a name or a number."""
    return letter.isalnum() or letter == "_"


#: sections
