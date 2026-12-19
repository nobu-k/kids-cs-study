from collections.abc import Callable


class Contrary:
    """A program that does the opposite of what `halts` says about it."""

    def __init__(self, halts: Callable[[Contrary], bool]) -> None:
        # A function: it gets a program and returns True if it thinks that it stops.
        self.halts = halts

    def run(self) -> str:
        """Returns "stops" or "runs forever"."""
        #: begin
        if self.halts(self):
            return "runs forever"
        return "stops"
        #: end
