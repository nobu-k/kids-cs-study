# Common words. The most common ones come first.
WORDS = """
the of and to a in is you that it he was for on are as with his they i at be this
have from or one had by word but not what all were we when your can said there use an each
which she do how their if will up other about out many then them these so some her would make
like him into time has look two more write go see number no way could people my than first
water been call who oil its now find long down day did get come made may part over new sound
take only little work know place year live me back give most very after thing our just name
good sentence man think say great where help through much before line right too mean old any
same tell boy follow came want show also around form three small set put end does another well
large must big even such because turn here why ask went men read need land different home us
move try kind hand picture again change off play spell air away animal house point page letter
mother answer found study still learn should world high every near add food between own below
country plant last school father keep tree never start city earth eye light thought head under
story saw left few while along might close something seem next hard open example begin life
always those both paper together got group often run important until children side feet car mile
night walk white sea began grow took river four carry state once book hear stop without second
later miss idea enough eat face watch far really almost let above girl sometimes mountain cut
young talk soon list song being leave family friend yesterday tomorrow today morning evening
week month weather summer winter happy beautiful question problem computer program receive send
dear thank hope cat dog mouse horse bird fish bread tea milk cup garden street train
""".split()

TEXT = """Dear frend, I recieve a leter evry day, and I allways anser it at onse.
Tommorow I will wriet about the wether and the gardn. I hop you are hapy."""


def test_a_letter_full_of_mistakes():
    import sys

    # You can write your own text into the standard input.
    ranks = {word: rank for rank, word in enumerate(WORDS)}
    text = sys.stdin.read() or TEXT
    result = check_text(text, make_trie(WORDS), ranks)
    for word, suggestions in result.items():
        print(f"      {word:<12} {', '.join(suggestions) or '(no idea)'}")
    check_equal("the unknown words", sorted(result), sorted(unknown_words(text, set(WORDS))))


def test_a_small_dictionary():
    words = ["the", "cat", "car", "sleeps"]
    ranks = {word: rank for rank, word in enumerate(words)}
    result = check_text("The caz sleps.", make_trie(words), ranks)
    check_equal("the result for 'The caz sleps.'", result, {"caz": ["cat", "car"], "sleps": ["sleeps"]})


def test_no_mistakes():
    check_equal("the result for 'The cat'", check_text("The cat", make_trie(["the", "cat"]), {"the": 0, "cat": 1}), {})
