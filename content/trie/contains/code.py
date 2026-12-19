def contains(self, word: str) -> bool:
    """Returns True if `word` is in the trie."""
    #: begin
    node = self._find_node(word)
    return node is not None and node.is_word
    #: end
