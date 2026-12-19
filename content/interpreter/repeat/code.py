def repeat(count: Expression, body: Block) -> Block:
    """Returns statements that execute the body `count` times."""
    #: begin
    left = Name("left")
    one_less = Set("left", Operation(left, "-", Number(1)))
    return [Set("left", count), While(Operation(left, ">", Number(0)), body + [one_less])]
    #: end
