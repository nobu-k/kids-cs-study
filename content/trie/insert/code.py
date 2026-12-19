def insert(self, word: str) -> None:
    """Adds `word`."""
    #: begin
    node = self._root
    for letter in word:
        if letter not in node.children:
            node.children[letter] = Node()
        node = node.children[letter]
    node.is_word = True
    #: end
