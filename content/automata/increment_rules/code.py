def run_machine(rules: Rules, text: str, limit: int = 10000) -> str:
    """Runs a machine from the state "a" until it stops. Returns the text on the tape."""
    machine = Machine("a", text)
    for _ in range(limit):
        if not step(machine, rules):
            return "".join(symbol for _, symbol in sorted(machine.tape.items())).strip("_")
    return f"not stopped after {limit} steps"


def increment_rules() -> Rules:
    """Returns the rules that add 1 to a binary number."""
    #: begin
    return {
        ("a", "0"): ("0", 1, "a"),
        ("a", "1"): ("1", 1, "a"),
        ("a", "_"): ("_", -1, "b"),
        ("b", "1"): ("0", -1, "b"),
        ("b", "0"): ("1", -1, "end"),
        ("b", "_"): ("1", -1, "end"),
    }
    #: end
