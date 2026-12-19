#: baseline Process: a program and everything that the kernel knows about it
from dataclasses import dataclass
from typing import Any

# What a program can do:
#
# ("add", 5)    adds 5 to the value
# ("jump", 0)   goes to the instruction 0, if the value is not 0
# ("call", "print", 0), ("call", "sleep", 3) and ("call", "exit", 0)
#               ask the kernel to do something
type Instruction = tuple[Any, ...]

# What a program asks the kernel to do, e.g. ("sleep", 3).
type Call = tuple[str, int]


@dataclass
class Process:
    program: list[Instruction]
    # The index of the next instruction.
    position: int = 0
    # The only register of the processor.
    value: int = 0
    # "ready", "sleeping" or "ended"
    state: str = "ready"
    # When a sleeping process wants to go on.
    wake_at: int = 0


#: sections
