def chain() -> list[tuple[str, int]]:
    """Creates three blocks that are in order."""
    blocks, before = [], 0
    for text in ("Ana pays Ben 5", "Ben pays Cem 2", "Cem pays Ana 1"):
        before = link(before, text)
        blocks.append((text, before))
    return blocks


def test_a_chain_in_order():
    check_equal("first_wrong_block(chain)", first_wrong_block(chain()), None)
    check_equal("first_wrong_block([])", first_wrong_block([]), None)


def test_a_changed_text():
    blocks = chain()
    blocks[1] = ("Ben pays Cem 200", blocks[1][1])
    check_equal("after changing the text in block 1", first_wrong_block(blocks), 1)


def test_a_repaired_fingerprint():
    blocks = chain()
    text = "Ana pays Ben 500"
    blocks[0] = (text, link(0, text))
    check_equal("after changing block 0 and its fingerprint", first_wrong_block(blocks), 1)
