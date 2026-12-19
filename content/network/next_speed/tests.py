def test_two_senders():
    first, second = 1, 1
    rows = [["."] * 120 for _ in range(41)]
    for time in range(120):
        lost = first + (second if time >= 40 else 0) > 40
        rows[40 - min(first, 40)][time] = "b"
        if time >= 40:
            rows[40 - min(second, 40)][time] = "o"
            second = next_speed(second, lost) or 1
        first = next_speed(first, lost) or 1
    show_picture("The speed of two senders. Time goes from the left to the right.", rows)
    check_equal("Do both have a fair share at the end?", abs(first - second) <= 2, True)


def test_everything_arrives():
    check_equal("next_speed(7, False)", next_speed(7, False), 8)


def test_a_packet_was_lost():
    check_equal("next_speed(20, True)", next_speed(20, True), 10)
    check_equal("next_speed(5, True)", next_speed(5, True), 2)
    check_equal("next_speed(1, True)", next_speed(1, True), 1)
