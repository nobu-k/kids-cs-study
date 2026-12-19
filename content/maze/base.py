#: provided deque (a queue as in the topic Queue), types Position and Maze
from collections import deque

# A row and a column, both counted from 0.
type Position = tuple[int, int]

# The rows of the map, from top to bottom. Each row is a list of letters.
type Maze = list[list[str]]


#: sections
