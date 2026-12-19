# Functions used by the tests.
def check_gate(name, gate, expected):
    """Checks a gate with two inputs for 00, 01, 10 and 11."""
    for number, bit in enumerate(expected):
        a, b = number // 2, number % 2
        check_equal(f"{name}({a}, {b})", gate(a, b), bit)
