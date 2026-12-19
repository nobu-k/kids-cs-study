def merge(left: list[int], right: list[int]) -> list[int]:
    """Returns a sorted list with all numbers of two sorted lists."""
    result = []
    i = j = 0
    #: begin
    while i < len(left) and j < len(right):
        if right[j] < left[i]:
            result.append(right[j])
            j += 1
        else:
            result.append(left[i])
            i += 1
    result.extend(left[i:])
    result.extend(right[j:])
    return result
    #: end
