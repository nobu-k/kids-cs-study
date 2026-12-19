import sys

PROGRAM = """price = 20
count = 3
total = price * count
total - total * 0.1
(price + 5) * count
price +
"""

variables = {}
for line in (sys.stdin.read() or PROGRAM).splitlines():
    if not line.strip():
        continue
    try:
        result = f"{run_line(line, variables):g}"
    except (ValueError, ZeroDivisionError) as error:
        result = f"mistake: {error}"
    print(f"{line:<24} {result}")
