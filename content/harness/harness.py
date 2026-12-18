# The code below runs the tests and prints the results.
import sys
import traceback


class CheckFailed(Exception):
    """A test found a wrong value."""


def check_equal(what, actual, expected):
    if actual != expected:
        raise CheckFailed(f"{what}: expected {expected!r}, got {actual!r}")


def check_raises(what, error, action):
    try:
        action()
    except error:
        return
    raise CheckFailed(f"{what}: expected {error.__name__}")


def describe_failure(error):
    if isinstance(error, CheckFailed):
        return [str(error)]
    # Skip the frame of run_tests and show the innermost calls.
    frames = traceback.extract_tb(error.__traceback__)[1:][-5:]
    lines = [f"{type(error).__name__}: {error}"]
    lines += [f"  line {frame.lineno}, in {frame.name}" for frame in frames]
    return lines


def run_tests(tests):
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
