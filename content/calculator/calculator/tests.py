PROGRAM = """price = 20
count = 3
total = price * count
total - total * 0.1
(price + 5) * count
price +
"""


def test_a_program():
    import sys

    # You can write your own program into the standard input.
    lines = [line for line in (sys.stdin.read() or PROGRAM).splitlines() if line.strip()]
    results = run_program(lines)
    for line, result in zip(lines, results):
        print(f"      {line:<24} {result}")
    check_equal("the number of results", len(results), len(lines))


def test_lines_use_earlier_results():
    check_equal("run_program(['a = 2', 'b = a * 4', 'a + b'])", run_program(["a = 2", "b = a * 4", "a + b"]), ["2", "8", "10"])


def test_go_on_after_a_mistake():
    results = run_program(["a = 5", "a +", "x", "a * 2"])
    check_equal("the first and the last result", [results[0], results[-1]], ["5", "10"])
    for result in results[1:3]:
        check_equal(f"Does {result!r} begin with 'mistake: '?", result.startswith("mistake: "), True)


def test_nothing_to_run():
    check_equal("run_program([])", run_program([]), [])
