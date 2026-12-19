NAMES = ["stop", "set", "load", "store", "print", "add", "subtract", "jump", "jump_if_zero"]


def encode(name, number):
    """Returns an instruction as a single number. `number` is less than 100."""
    return NAMES.index(name) * 100 + number


def decode(code):
    """Returns the name and the number of an instruction."""
    #: begin
    return NAMES[code // 100], code % 100
    #: end
