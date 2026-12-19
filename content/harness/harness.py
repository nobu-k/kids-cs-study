# The code below runs the tests and prints the results.
import sys
import time
import traceback
from collections.abc import Callable, Iterable
from types import FunctionType


class CheckFailed(Exception):
    """A test found a wrong value."""


def check_equal(what: str, actual: object, expected: object) -> None:
    if actual != expected:
        raise CheckFailed(f"{what}:\n  expected {expected!r}\n  got      {actual!r}")


def check_raises(what: str, error: type[Exception], action: Callable[[], object]) -> None:
    try:
        action()
    except error:
        return
    raise CheckFailed(f"{what}: expected {error.__name__}")


def check_finishes(
    name: str, sizes: list[int], run: Callable[[int], object], expected: object
) -> None:
    """Calls `run` for inputs that get larger, and checks the result for the last one.

    The page shows the times, and how long it takes if the last one never finishes.
    """
    for size in sizes:
        print(f"@try\t{name}\t{size}", flush=True)
        start = time.perf_counter()
        result = run(size)
        print(f"@time\t{1000 * (time.perf_counter() - start):.4f}", flush=True)
    check_equal(f"the result for {size} {name}", result, expected)


def show_picture(caption: str, rows: Iterable[Iterable[object]]) -> None:
    """Shows a picture on the page. Several pictures in a test are an animation.

    Each character of a row is a cell. The digits 0 to 9 are gray, from black to white.
    The letters r, g, b, y, o, p, c and m are colors, # is the color of the text, and
    everything else is empty.
    """
    picture = "/".join("".join(str(cell) for cell in row) for row in rows)
    print(f"@picture\t{caption}\t{picture}", flush=True)


def describe_failure(error: Exception) -> list[str]:
    # Skip the frame of run_tests. The next one is the test.
    frames = traceback.extract_tb(error.__traceback__)[1:]
    if isinstance(error, CheckFailed):
        return str(error).split("\n") + [f"  line {frames[0].lineno}"]
    # Show the innermost calls, but a line that calls itself only once.
    calls = dict.fromkeys(f"  line {frame.lineno}, in {frame.name}" for frame in frames[-5:])
    return [f"{type(error).__name__}: {error}", *calls]


def run_tests(tests: list[FunctionType]) -> None:
    passed = 0
    for test in tests:
        name = test.__name__.removeprefix("test_").replace("_", " ")
        try:
            test()
        except Exception as error:
            print(f"FAIL  {name}")
            for line in describe_failure(error):
                print(f"      {line}")
        else:
            print(f"ok    {name}")
            passed += 1
    if passed < len(tests):
        print(f"\n{passed} of {len(tests)} tests passed.")
        sys.exit(1)
    print(f"\nAll {len(tests)} tests passed.")


run_tests([value for name, value in list(globals().items()) if name.startswith("test_")])
