def insert_all(numbers: list[int]) -> float:
    def action() -> None:
        tree = SearchTree()
        for number in numbers:
            tree.insert(number)

    return time_of(action)


def random_order(count: int) -> float:
    return insert_all(random_numbers(count))


def ascending_order(count: int) -> float:
    return insert_all(list(range(count)))


def measure_all() -> None:
    cases = {"random order": random_order, "ascending order": ascending_order}
    measure("Inserting n elements into a search tree", "n", [50, 100, 200, 400, 600, 800], cases)
