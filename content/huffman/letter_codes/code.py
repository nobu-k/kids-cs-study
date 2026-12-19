def letter_codes(tree):
    """Returns the code of each letter in the tree."""
    codes = {}
    add_codes(tree, "", codes)
    return codes


def add_codes(tree, way, codes):
    """Adds the codes of the letters in `tree` to `codes`. `way` leads to this tree."""
    #: begin
    if isinstance(tree, Leaf):
        codes[tree.letter] = way
    else:
        add_codes(tree.left, way + "0", codes)
        add_codes(tree.right, way + "1", codes)
    #: end
