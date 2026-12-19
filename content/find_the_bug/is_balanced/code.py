PARTNERS = {")": "(", "]": "[", "}": "{"}


def is_balanced(text: str) -> bool:
    """Returns whether each bracket in `text` has a partner in the right order."""
    #: bug
    stack = []
    for sign in text:
        if sign in "([{":
            stack.append(sign)
        elif sign in ")]}":
            if len(stack) == 0 or stack.pop() != PARTNERS[sign]:
                return False
    return True
    #: begin
    stack = []
    for sign in text:
        if sign in "([{":
            stack.append(sign)
        elif sign in ")]}":
            if len(stack) == 0 or stack.pop() != PARTNERS[sign]:
                return False
    return len(stack) == 0
    #: end
