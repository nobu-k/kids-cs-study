def remove(self, word: str) -> bool:
    """Removes `word`. Returns False if it is not in the trie."""
    return self._remove_from(self._root, word)

def _remove_from(self, node: Node, rest: str) -> bool:
    """Removes the word that you reach from `node` with the letters of `rest`."""
    #: begin
    if rest == "":
        was_word = node.is_word
        node.is_word = False
        return was_word
    child = node.children.get(rest[0])
    if child is None or not self._remove_from(child, rest[1:]):
        return False
    if not child.is_word and not child.children:
        del node.children[rest[0]]
    return True
    #: end
