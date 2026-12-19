# The maze from the description of parse_maze.
SAMPLE = """\
#######
#S  # #
# # # #
# #   #
# ###G#
#######"""


def maze_of(text: str) -> Maze:
    """Creates a maze for the tests."""
    return [[character for character in line] for line in text.split("\n")]
