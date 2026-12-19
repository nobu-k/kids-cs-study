def test_one_object():
    memory = {1: [2, 3], 2: [], 3: [], 4: [3]}
    check_equal("sweep(memory, [1])", sweep(memory, [1]), 1)
    check_equal("the memory after that", memory, {1: [2, 3], 2: [], 3: []})


def test_a_circle():
    memory = {1: [], 2: [3], 3: [2]}
    check_equal("sweep(memory, [1])", sweep(memory, [1]), 2)
    check_equal("the memory after that", memory, {1: []})


def test_no_garbage():
    memory = {1: [2], 2: []}
    check_equal("sweep(memory, [1])", sweep(memory, [1]), 0)
    check_equal("the memory after that", memory, {1: [2], 2: []})


def test_only_garbage():
    memory = {1: [2], 2: []}
    check_equal("sweep(memory, [])", sweep(memory, []), 2)
    check_equal("the memory after that", memory, {})
