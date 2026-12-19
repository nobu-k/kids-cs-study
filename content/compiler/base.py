#: include ../shared/language.py
#: baseline The instructions of the machine
from typing import Any

# An instruction is a tuple with its name:
#
#     ("push", 3)             put 3 on the stack
#     ("calculate", "+")      take two values from the stack, and put the result on it
#     ("load", "x")           put the value of the variable x on the stack
#     ("store", "x")          take a value from the stack, and store it in x
#     ("print",)              take a value from the stack, and print it
#     ("skip", 2)             skip the next 2 instructions; ("skip", -5) goes back
#     ("skip_if_zero", 2)     take a value from the stack, and skip only if it is 0
type Code = list[tuple[Any, ...]]


#: sections
