#: baseline Number (value), Name (name) and Operation (left, operator, right)
# An expression is an object of one of these classes.
type Expression = Number | Name | Operation


class Number:
    """A number like 12 or 3.5."""

    def __init__(self, value: float) -> None:
        self.value = value


class Name:
    """The name of a variable."""

    def __init__(self, name: str) -> None:
        self.name = name


class Operation:
    """Two expressions with an operator between them: +, -, * or /."""

    def __init__(self, left: Expression, operator: str, right: Expression) -> None:
        self.left = left
        self.operator = operator
        self.right = right


#: sections
