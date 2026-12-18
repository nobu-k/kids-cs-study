def evaluate_postfix(words):
    """Returns the value of an expression in postfix notation.

    Each word is a number or one of the operators +, - and *.
    """
    #: begin
    numbers = Stack()
    for word in words:
        if word in ["+", "-", "*"]:
            right = numbers.pop()
            left = numbers.pop()
            if word == "+":
                numbers.push(left + right)
            elif word == "-":
                numbers.push(left - right)
            else:
                numbers.push(left * right)
        else:
            numbers.push(int(word))
    return numbers.pop()
    #: end
