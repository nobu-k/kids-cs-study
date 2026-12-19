def brackets_match(text: str) -> bool:
    """Returns True if every bracket in `text` is closed by a matching one.

    The brackets are (), [] and {}. All other characters are ignored.
    """
    #: begin
    closing = {"(": ")", "[": "]", "{": "}"}
    expected = Stack()
    for character in text:
        if character in closing:
            expected.push(closing[character])
        elif character in ")]}":
            if len(expected) == 0 or expected.pop() != character:
                return False
    return len(expected) == 0
    #: end
