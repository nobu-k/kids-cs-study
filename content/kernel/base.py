#: baseline Process: a program and everything that the kernel knows about it
from dataclasses import dataclass


@dataclass
class Process:
    # A list of instructions. Each one is a tuple:
    #   ("add", 5)    adds 5 to the value
    #   ("jump", 0)   goes to the instruction 0, if the value is not 0
    #   ("call", "print", 0), ("call", "sleep", 3) and ("call", "exit", 0)
    #                 ask the kernel to do something
    program: list
    # The index of the next instruction.
    position: int = 0
    # The only register of the processor.
    value: int = 0
    # "ready", "sleeping" or "ended"
    state: str = "ready"
    # When a sleeping process wants to go on.
    wake_at: int = 0


#: sections
