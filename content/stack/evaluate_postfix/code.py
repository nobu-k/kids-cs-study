def calculate(left: int, operator: str, right: int) -> int:
    """Returns the value of e.g. 3 + 4."""
    if operator == "+":
        return left + right
    if operator == "-":
        return left - right
    return left * right


def evaluate_postfix(words: list[str]) -> int:
    """Returns the value of an expression in postfix notation.

    Each word is a number or one of the operators +, - and *.
    """
    #: begin
    numbers = Stack()
    for word in words:
        if word in ["+", "-", "*"]:
            right = numbers.pop()
            left = numbers.pop()
            numbers.push(calculate(left, word, right))
        else:
            numbers.push(int(word))
    return numbers.pop()
    #: end
