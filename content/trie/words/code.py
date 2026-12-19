def words(self) -> list[str]:
    """Returns all words in alphabetical order."""
    result = []
    self._collect(self._root, "", result)
    return result

def _collect(self, node: Node, beginning: str, result: list[str]) -> None:
    """Appends the words below `node` to `result`. `beginning` are the letters on the way to it."""
    #: begin
    if node.is_word:
        result.append(beginning)
    for letter in sorted(node.children):
        self._collect(node.children[letter], beginning + letter, result)
    #: end
