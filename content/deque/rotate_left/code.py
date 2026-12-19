def rotate_left(self, count: int) -> None:
    """Moves the first `count` elements to the back, one after the other."""
    #: begin
    if self._length > 0:
        for _ in range(count):
            self.push_back(self.pop_front())
    #: end
