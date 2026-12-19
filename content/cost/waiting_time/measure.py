def measured(photos: int) -> float:
    # All photos are different, so that every pair has to be compared.
    numbers = list(range(photos))
    return time_of(lambda: has_duplicates(numbers))


def predicted(photos: int) -> float:
    # Only 1,000 and 2,000 photos are measured here. Your function calculates the rest.
    seconds_for_1000 = min(measured(1000) for _ in range(5))
    seconds_for_2000 = min(measured(2000) for _ in range(5))
    return waiting_time(seconds_for_1000, seconds_for_2000, photos)


def measure_all() -> None:
    cases = {"measured": measured, "predicted": predicted}
    measure("Comparing all photos", "photos", [1000, 2000, 4000], cases)
