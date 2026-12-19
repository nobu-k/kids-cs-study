def to_postfix(words: list[str]) -> list[str]:
    """Translates an expression into postfix notation.

    Each word is a number, one of the operators +, - and *, or a bracket ( or ).
    Returns a list of words.
    """
    result = []
    waiting = Stack()
    for word in words:
        #: bug
        # TODO: add the two cases for brackets
        if word in ["+", "-", "*"]:
        #: begin
        if word == "(":
            waiting.push(word)
        elif word == ")":
            while waiting.peek() != "(":
                result.append(waiting.pop())
            waiting.pop()
        elif word in ["+", "-", "*"]:
        #: end
            while len(waiting) > 0 and precedence(waiting.peek()) >= precedence(word):
                result.append(waiting.pop())
            waiting.push(word)
        else:
            result.append(word)
    while len(waiting) > 0:
        result.append(waiting.pop())
    return result
