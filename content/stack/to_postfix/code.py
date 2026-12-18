def precedence(word):
    """Returns how strongly an operator binds its operands."""
    return {"(": 0, "+": 1, "-": 1, "*": 2}[word]


def to_postfix(words):
    """Translates an expression into postfix notation.

    Each word is a number, one of the operators +, - and *, or a bracket ( or ).
    Returns a list of words.
    """
    #: begin
    result = []
    waiting = Stack()
    for word in words:
        if word == "(":
            waiting.push(word)
        elif word == ")":
            while waiting.peek() != "(":
                result.append(waiting.pop())
            waiting.pop()
        elif word in ["+", "-", "*"]:
            while len(waiting) > 0 and precedence(waiting.peek()) >= precedence(word):
                result.append(waiting.pop())
            waiting.push(word)
        else:
            result.append(word)
    while len(waiting) > 0:
        result.append(waiting.pop())
    return result
    #: end
