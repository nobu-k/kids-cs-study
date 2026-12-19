#: baseline The tree of a program: Number, Name, Operation, Call, Set, Print, If, While, Function
import re
from collections import deque
from dataclasses import dataclass


# Expressions, which have a value
type Expression = Number | Name | Operation | Call


@dataclass
class Number:
    """12"""

    value: int


@dataclass
class Name:
    """x"""

    name: str


@dataclass
class Operation:
    """x + 1, with the operators + - * / % < > =="""

    left: Expression
    operator: str
    right: Expression


@dataclass
class Call:
    """square(x)"""

    name: str
    arguments: list[Expression]


# Statements, which do something
type Statement = Set | Print | If | While | Function
type Block = list[Statement]


@dataclass
class Set:
    """x = 12"""

    name: str
    value: Expression


@dataclass
class Print:
    """print x"""

    value: Expression


@dataclass
class If:
    """if x > 0 { ... } else { ... }"""

    condition: Expression
    then: Block
    otherwise: Block


@dataclass
class While:
    """while x > 0 { ... }"""

    condition: Expression
    body: Block


@dataclass
class Function:
    """function square(x) { result = x * x }"""

    name: str
    parameters: list[str]
    body: Block


#: provided apply(operator, left, right), which calculates 2 + 3 or 2 < 3 (1 is true, 0 is false)
def apply(operator: str, left: int, right: int) -> int:
    if operator == "+":
        return left + right
    if operator == "-":
        return left - right
    if operator == "*":
        return left * right
    if operator == "/":
        return left // right
    if operator == "%":
        return left % right
    if operator == "<":
        return int(left < right)
    if operator == ">":
        return int(left > right)
    return int(left == right)


#: provided parse(text), which turns a program into its tree, like in the calculator
OPERATORS = [["<", ">", "=="], ["+", "-"], ["*", "/", "%"]]


def parse(text: str) -> Block:
    """Returns the statements of a program."""
    return parse_block(deque(re.findall(r"\w+|==|\S", text)))


def parse_block(words: deque[str]) -> Block:
    result = []
    while words and words[0] != "}":
        result.append(parse_statement(words))
    if words:
        words.popleft()
    return result


def parse_statement(words: deque[str]) -> Statement:
    first = words.popleft()
    if first == "print":
        return Print(parse_expression(words))
    if first == "if":
        condition = parse_expression(words)
        expect(words, "{")
        then = parse_block(words)
        otherwise = []
        if words and words[0] == "else":
            words.popleft()
            expect(words, "{")
            otherwise = parse_block(words)
        return If(condition, then, otherwise)
    if first == "while":
        condition = parse_expression(words)
        expect(words, "{")
        return While(condition, parse_block(words))
    if first == "function":
        name = words.popleft()
        expect(words, "(")
        parameters = []
        while words[0] != ")":
            parameters.append(words.popleft())
            if words[0] == ",":
                words.popleft()
        words.popleft()
        expect(words, "{")
        return Function(name, parameters, parse_block(words))
    expect(words, "=")
    return Set(first, parse_expression(words))


def parse_expression(words: deque[str], level: int = 0) -> Expression:
    if level == len(OPERATORS):
        return parse_value(words)
    result = parse_expression(words, level + 1)
    while words and words[0] in OPERATORS[level]:
        result = Operation(result, words.popleft(), parse_expression(words, level + 1))
    return result


def parse_value(words: deque[str]) -> Expression:
    word = words.popleft()
    if word == "(":
        result = parse_expression(words)
        expect(words, ")")
        return result
    if word.isdigit():
        return Number(int(word))
    if not words or words[0] != "(":
        return Name(word)
    words.popleft()
    arguments = []
    while words[0] != ")":
        arguments.append(parse_expression(words))
        if words[0] == ",":
            words.popleft()
    words.popleft()
    return Call(word, arguments)


def expect(words: deque[str], expected: str) -> None:
    word = words.popleft() if words else "the end"
    if word != expected:
        raise SyntaxError(f"{expected} is missing before {word}")


