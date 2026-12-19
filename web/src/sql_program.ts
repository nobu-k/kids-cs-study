/**
 * Runs SQL programs. Python contains the database engine SQLite, so a program in SQL
 * becomes a Python program that creates a database, runs the student's statements, and
 * compares the results with what the tests expect.
 *
 * Comments with an "@" divide the program:
 *
 *   CREATE TABLE ...            the tables, which are provided
 *   -- @query                   what follows are the student's statements
 *   SELECT ...
 *   -- @test the example        the first test; each of them gets a new database
 *   INSERT INTO ...             optional: changes the data before the student's statements
 *   -- @expect in order         the table that the student's last SELECT has to return: its
 *   -- name | born              columns and its rows. The order matters only with "in order",
 *   -- Emma | 1815              and the names of the columns only with "named".
 *
 * Without any test, the results of all statements are shown.
 *
 * Other comments in a test work on the database after the student's statements:
 *
 *   -- @check SELECT ...        a query whose result the next @expect describes
 *   -- @plan SELECT ...         the same for the way in which the engine finds the result
 *   -- @then INSERT ...         a statement that must work
 *   -- @refuse INSERT ...       a statement that breaks a rule of the tables
 *   -- @steps 500               how many steps the student's statements may take at most
 */
const HARNESS = String.raw`
import collections
import json
import re
import sqlite3
import sys

# A query without an end is stopped after this number of steps.
MAX_STEPS = 20_000_000
STRIDE = 50
MAX_ROWS = 12


class Failure(Exception):
    """A test found a problem. The arguments are the lines that describe it."""


def statements(sql):
    """Splits a program into pairs of position and statement."""
    start = 0
    for match in re.finditer(";", sql):
        if sqlite3.complete_statement(sql[start : match.end()]):
            yield start, sql[start : match.end()]
            start = match.end()
    if re.sub(r"--[^\n]*|/\*.*?\*/", "", sql[start:], flags=re.DOTALL).strip():
        yield start, sql[start:]


def text_of(value):
    if value is None:
        return "NULL"
    if isinstance(value, float):
        return f"{value:.2f}".rstrip("0").rstrip(".")
    return str(value)


def place_of(message, statement):
    """Returns the position of what the message is about."""
    match = re.search(r'near "(.+?)":|no such \w+: (?:\w+\.)?(\w+)|column name: (?:\w+\.)?(\w+)', message)
    if match:
        word = re.escape(next(group for group in match.groups() if group))
        places = list(re.finditer(rf"(?<!\w){word}(?!\w)", statement))
        if len(places) == 1:
            return places[0].start()
    return re.match(r"(?:\s|--[^\n]*\n)*", statement).end()


def execute(database, sql, first_line=None):
    """Runs all statements and returns the last table, as a pair of columns and rows."""
    result = None
    for start, statement in statements(sql):
        try:
            cursor = database.execute(statement)
            if cursor.description:
                names = [column[0] for column in cursor.description]
                result = names, [tuple(map(text_of, row)) for row in cursor.fetchall()]
        except sqlite3.Error as error:
            message = str(error)
            if message == "interrupted":
                message = "This does not finish. It was stopped after 20 million steps."
            if first_line is None:
                raise Failure(message, "after: " + " ".join(statement.split())) from None
            line = first_line + sql[: start + place_of(message, statement)].count("\n")
            raise Failure(message, f"  line {line}") from None
    return result


def show(caption, columns, rows, marked=None, mark=""):
    """Shows a table on the page. The rows in the counter 'marked' get the mark."""
    left = collections.Counter(marked)
    marks = []
    for row in rows:
        marks.append(mark if left[row] > 0 else "")
        left[row] -= 1
    table = {"columns": columns, "rows": rows[:MAX_ROWS], "marks": marks[:MAX_ROWS], "all": len(rows)}
    print(f"@table\t{caption}\t{json.dumps(table)}", flush=True)


def count(number, what):
    return f"{number} {what}" + ("" if number == 1 else "s")


def compare(result, options, lines, captions):
    expected, *wanted = [tuple(cell.strip() for cell in line.removeprefix("--").split("|")) for line in lines]
    if result is None:
        raise Failure("This returns no table. Is there a SELECT?")
    columns, rows = result
    missing = collections.Counter(wanted) - collections.Counter(rows)
    extra = collections.Counter(rows) - collections.Counter(wanted)
    problems = []
    if len(columns) != len(expected):
        problems.append(f"There should be {count(len(expected), 'column')}, but there is {len(columns)}."
                        if len(columns) == 1 else
                        f"There should be {count(len(expected), 'column')}, but there are {len(columns)}.")
    else:
        if "named" in options and tuple(columns) != expected:
            problems.append("The columns should have these names: " + ", ".join(expected))
        if missing:
            number = sum(missing.values())
            problems.append(f"{count(number, 'row')} {'is' if number == 1 else 'are'} missing.")
        if extra:
            problems.append(f"{count(sum(extra.values()), 'row')} should not be there.")
        if not missing and not extra and "in order" in options and rows != wanted:
            problems.append("The rows are right, but not their order.")
    if problems:
        show(captions[0], columns, rows, extra, "wrong")
        show("Expected", expected, wanted, missing, "missing")
        raise Failure(*problems)


class Database(sqlite3.Connection):
    """A database in memory that counts its steps, and stops after too many."""

    steps = 0

    def count_steps(self):
        self.steps += STRIDE
        return self.steps > MAX_STEPS


def open_database(tables):
    database = sqlite3.connect(":memory:", isolation_level=None, factory=Database)
    database.execute("PRAGMA foreign_keys = ON")
    database.executescript(tables)
    database.set_progress_handler(database.count_steps, STRIDE)
    return database


def run_test(tables, query, first_line, body, is_first):
    database = open_database(tables)
    setup, *pieces = re.split(r"^-- @", body, flags=re.MULTILINE)
    database.executescript(setup)
    if not any(True for _ in statements(query)):
        raise Failure("There is no SQL yet.")
    database.steps = 0
    result = execute(database, query, first_line)
    steps = database.steps
    database.set_progress_handler(None, 0)
    captions = ["Your result", "Result"]
    for piece in pieces:
        head, *lines = piece.strip().split("\n")
        command, _, argument = head.partition(" ")
        if command == "expect":
            compare(result, argument, [line for line in lines if line.startswith("--")], captions)
            if is_first:
                show(captions[1], *result)
        elif command == "steps":
            print(f"      steps: {steps}")
            if steps > int(argument):
                raise Failure(f"The result is right, but it took {steps} steps. {argument} are enough.")
        else:
            statement = "\n".join([argument, *lines])
            if command == "refuse":
                try:
                    database.execute(statement)
                except sqlite3.IntegrityError:
                    continue
                except sqlite3.Error as error:
                    raise Failure(str(error), "after: " + argument) from None
                raise Failure("The database accepts this, but it should not:", argument)
            if command == "plan":
                _, rows = execute(database, "EXPLAIN QUERY PLAN " + statement)
                result = ["plan"], [row[-1:] for row in rows]
                captions = ["The plan", "The plan"]
            else:
                table = execute(database, statement)
                if command == "check":
                    result = table
                    captions = ["Your data afterwards", "The data afterwards"]


def explore(tables, query, first_line):
    """Runs a program without tests, and shows all its results."""
    database = open_database(tables)
    for start, statement in statements(query):
        line = first_line + query[:start].count("\n")
        changes = database.total_changes
        try:
            result = execute(database, statement, line)
        except Failure as failure:
            print("FAIL  your SQL")
            for text in failure.args:
                print(f"      {text}")
            sys.exit(1)
        words = " ".join(re.sub(r"--[^\n]*", "", statement).split())
        columns, rows = result or (["changed rows"], [(str(database.total_changes - changes),)])
        show(words if len(words) < 80 else words[:77] + "...", columns, rows)


def run_sql(program):
    tables, rest = re.split(r"^-- @query\n", program, maxsplit=1, flags=re.MULTILINE)
    query, *pieces = re.split(r"^-- @test (.*)\n", rest, flags=re.MULTILINE)
    tests = list(zip(pieces[::2], pieces[1::2]))
    if not tests:
        explore(tables, query, tables.count("\n") + 2)
        return
    passed = 0
    for number, (name, body) in enumerate(tests):
        try:
            run_test(tables, query, tables.count("\n") + 2, body, number == 0)
        except Failure as failure:
            print(f"FAIL  {name}")
            for line in failure.args:
                print(f"      {line}")
        else:
            print(f"ok    {name}")
            passed += 1
    if passed < len(tests):
        print(f"\n{passed} of {len(tests)} tests passed.")
        sys.exit(1)
    print(f"\nAll {len(tests)} tests passed.")

`;

/** The Python program that runs a program in SQL. */
export function sqlProgram(code: string): string {
  // A string in JSON is also one in Python.
  return HARNESS + "\nrun_sql(" + JSON.stringify(code) + ")\n";
}
