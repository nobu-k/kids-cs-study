def test_find_a_border():
    examples = clouds(11, 25, 18)
    # Show a red and a blue one in turns.
    examples = [one for pair in zip(examples[:25], examples[25:]) for one in pair]
    weights, bias = [0.5, 0], 0

    def answer(x: float, y: float) -> str:
        return "b" if fires(weights, bias, [x / 24 - 1, y / 24 - 1]) else "r"

    for step in range(150):
        if step % 10 == 0:
            show_map(f"After {step} examples", examples, answer)
        example = examples[step % 50]
        inputs = [example.x / 24 - 1, example.y / 24 - 1]
        weights, bias = learn(weights, bias, inputs, int(example.label == "b")) or (weights, bias)
    wrong = sum(answer(example.x, example.y) != example.label for example in examples)
    check_equal(f"{wrong} of 50 answers are wrong at the end. Is that at most 2?", wrong <= 2, True)


def test_it_should_have_fired():
    check_close("learn([1, -2], 0, [1, 3], 1)", learn([1, -2], 0, [1, 3], 1), ([2, 1], 1))


def test_it_was_too_eager():
    check_close("learn([1, 2], 0, [1, 3], 0)", learn([1, 2], 0, [1, 3], 0), ([0, -1], -1))


def test_the_answer_was_right():
    check_close("learn([1, 2], 0, [1, 3], 1)", learn([1, 2], 0, [1, 3], 1), ([1, 2], 0))
