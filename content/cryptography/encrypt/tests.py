SIZE = 24


def face() -> list[int]:
    """A face: a circle with two eyes and a mouth."""

    def bit(x: int, y: int) -> int:
        inside = x * x + y * y < 110
        eyes = abs(abs(x) - 4) < 2 and -6 < y < -1
        mouth = 3 < y and 30 < x * x + y * y < 60
        return int(inside and not eyes and not mouth)

    return [bit(x - 12, y - 12) for y in range(SIZE) for x in range(SIZE)]


def stripes() -> list[int]:
    return [int((x + y) % 8 < 4) for y in range(SIZE) for x in range(SIZE)]


def random_key() -> list[int]:
    number, key = 7, []
    for _ in range(SIZE * SIZE):
        number = number * 1103515245 + 12345 & 0x7FFFFFFF
        key.append(number >> 16 & 1)
    return key


def show(caption: str, bits: list[int]) -> None:
    cells = ["o" if bit else "." for bit in bits or []]
    show_picture(caption, [cells[i : i + SIZE] for i in range(0, len(cells), SIZE)] or ["."])


def test_the_example():
    check_equal("encrypt([1, 1, 0, 0], [1, 0, 1, 0])", encrypt([1, 1, 0, 0], [1, 0, 1, 0]), [0, 1, 1, 0])


def test_a_secret_picture():
    secret = encrypt(face(), random_key())
    show("Encrypted", secret)
    show("Decrypted with the same key", encrypt(secret, random_key()))
    check_equal("Is the decrypted picture right?", encrypt(secret, random_key()) == face(), True)


def test_the_same_key_twice():
    first, second = encrypt(face(), random_key()), encrypt(stripes(), random_key())
    show("The first secret picture", first)
    show("The second secret picture", second)
    show("Both together, without the key!", encrypt(first, second))
    check_equal("Is the key gone?", encrypt(first, second) == encrypt(face(), stripes()), True)
