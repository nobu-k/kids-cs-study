def precedence(word: str) -> int:
    """Returns how strongly an operator binds its operands."""
    return {"(": 0, "+": 1, "-": 1, "*": 2}[word]


def simple_to_postfix(words: list[str]) -> list[str]:
    """Translates an expression without brackets into postfix notation.

    Each word is a number or one of the operators +, - and *. Returns a list of words.
    """
    result = []
    waiting = Stack()
    #: begin
    for word in words:
        if word in ["+", "-", "*"]:
            while len(waiting) > 0 and precedence(waiting.peek()) >= precedence(word):
                result.append(waiting.pop())
            waiting.push(word)
        else:
            result.append(word)
    while len(waiting) > 0:
        result.append(waiting.pop())
    return result
    #: end
