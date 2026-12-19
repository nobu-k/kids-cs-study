# Functions used by the tests.
def text_of(node: Node) -> str:
    """Writes a tree like (10 20 | (1 5) (12) (30 40))."""
    keys = " ".join(map(str, node.keys))
    return f"({keys} | {' '.join(map(text_of, node.children))})" if node.children else f"({keys})"


def example() -> Node:
    """The tree of the first section."""
    return Node([20, 50], [Node([5, 10]), Node([30, 35, 40]), Node([60, 70])])
