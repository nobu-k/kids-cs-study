# Functions used by the tests.
def tree(root):
    """Creates a search tree with the given nodes."""
    result = SearchTree()
    result._root = root
    return result


def sample():
    """Creates the tree 5(2(1, 3), 8(7, 9))."""
    return tree(Node(5, Node(2, Node(1), Node(3)), Node(8, Node(7), Node(9))))


def shape(node):
    """Describes a tree: 5(2, 8) is a 5 with the children 2 and 8."""
    if node is None:
        return "-"
    if node.left is None and node.right is None:
        return str(node.value)
    return f"{node.value}({shape(node.left)}, {shape(node.right)})"


def check_tree(search_tree, expected):
    check_equal("the tree", shape(search_tree._root), expected)
