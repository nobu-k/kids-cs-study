# Functions used by the tests.
def root_of(parents, element):
    """Finds the root in a simple way, to compare with."""
    for _ in parents:
        element = parents[element]
    return element


def groups_of(parents):
    """Returns the groups as a sorted list of sorted lists."""
    groups = {}
    for element in range(len(parents)):
        groups.setdefault(root_of(parents, element), []).append(element)
    return sorted(groups.values())
