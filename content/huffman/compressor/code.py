def compress(text: str) -> tuple[str, Branch]:
    """Returns the bits of the compressed text, and the tree to read them."""
    #: begin
    tree = build_tree(count_letters(text))
    return encode(text, letter_codes(tree)), tree
    #: end
