# Functions used by the tests.
def vector_of(values):
    """Creates a vector with the given elements."""
    vector = Vector()
    for value in values:
        vector.push(value)
    return vector


def elements(vector):
    """Returns the elements as a list."""
    return [vector[i] for i in range(len(vector))]


def check_free_slots(vector):
    """Checks that the slots after the last element are empty."""
    for i in range(len(vector), len(vector._buffer)):
        check_equal(f"slot {i}, which is not in use,", vector._buffer[i], None)
