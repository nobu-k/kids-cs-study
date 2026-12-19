def decode(bits: str, tree: Branch) -> str:
    """Returns the text that was encoded as `bits` with the codes of `tree`."""
    #: begin
    letters = []
    node = tree
    for bit in bits:
        node = node.left if bit == "0" else node.right
        if isinstance(node, Leaf):
            letters.append(node.letter)
            node = tree
    return "".join(letters)
    #: end
