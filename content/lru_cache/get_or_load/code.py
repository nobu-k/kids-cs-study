def get_or_load(self, key: str, load: Callable[[str], int]) -> int:
    """Returns the value for `key`. If it is unknown, gets it from `load(key)` and stores it."""
    #: begin
    value = self.get(key)
    if value is None:
        value = load(key)
        self.put(key, value)
    return value
    #: end
