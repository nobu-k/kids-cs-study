# Functions used by the tests.
import json


def show_table(caption: str, table: Table) -> None:
    """Shows a table on the page."""
    rows = [[str(value) for value in row] for row in table.rows]
    print("@table\t" + caption + "\t" + json.dumps({"columns": table.columns, "rows": rows}))
