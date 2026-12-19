ORDER_OF_STEPS = ["FROM", "JOIN", "WHERE", "GROUP", "ORDER", "LIMIT", "SELECT"]


def plan(clauses: dict[str, list[str]]) -> list[str]:
    """Returns the keywords of the query in the order of execution."""
    #: begin
    return [step for step in ORDER_OF_STEPS if step in clauses]
    #: end
