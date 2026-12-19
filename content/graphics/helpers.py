# Functions used by the tests.
#: include ../shared/check_close.py


def rows_of(canvas):
    """The rows of a canvas as texts."""
    return ["".join(row) for row in canvas]
