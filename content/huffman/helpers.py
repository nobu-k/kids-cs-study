# Functions used by the tests.
def describe(tree: Tree) -> str:
    """Returns a tree as text, e.g. (a (b c)) for a on the left, and b and c on the right."""
    if isinstance(tree, Leaf):
        return tree.letter
    return f"({describe(tree.left)} {describe(tree.right)})"


def sample_tree() -> Branch:
    """Creates the tree from the description of letter_codes: (a ((c d) (b r)))."""
    right = Branch(Branch(Leaf("c"), Leaf("d")), Branch(Leaf("b"), Leaf("r")))
    return Branch(Leaf("a"), right)


SAMPLE_CODES = {"a": "0", "c": "100", "d": "101", "b": "110", "r": "111"}
