#: baseline Number (value), Name (name) and Operation (left, operator, right)
class Number:
    """A number like 12 or 3.5."""

    def __init__(self, value):
        self.value = value


class Name:
    """The name of a variable."""

    def __init__(self, name):
        self.name = name


class Operation:
    """Two expressions with an operator between them: +, -, * or /."""

    def __init__(self, left, operator, right):
        self.left = left
        self.operator = operator
        self.right = right


#: sections
