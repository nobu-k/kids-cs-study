def attention(question, keys, values):
    """Returns the average of the values. The better the key fits, the more a value counts."""
    #: begin
    scores = [sum(a * b for a, b in zip(question, key)) for key in keys]
    return sum(chance * value for chance, value in zip(chances(scores, 1), values))
    #: end
