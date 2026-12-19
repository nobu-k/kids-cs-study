def check(records: list[str], expected: list[str]) -> None:
    check_equal(f"intact_records({records})", intact_records(records), expected)


def test_the_last_record_is_damaged():
    check(["11:set size 10", "12:set name An"], ["set size 10"])


def test_everything_is_fine():
    check(["7:set a 1", "8:delete a"], ["set a 1", "delete a"])


def test_nothing_after_the_damage_counts():
    check(["7:set a 1", "9:set b", "7:set c 3"], ["set a 1"])


def test_a_colon_in_the_text():
    check(["12:set time 9:3", "8:set t 93"], ["set time 9:3", "set t 93"])


def test_no_records():
    check([], [])
