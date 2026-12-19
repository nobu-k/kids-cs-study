def may_call(rules, call):
    """Returns whether the first rule that fits allows the call."""
    #: begin
    for allowed, name in rules:
        if name in (call, "*"):
            return allowed
    return False
    #: end
