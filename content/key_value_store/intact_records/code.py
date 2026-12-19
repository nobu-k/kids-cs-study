def intact_records(records: list[str]) -> list[str]:
    """Returns the texts of all records before the first damaged one."""
    texts = []
    #: begin
    for record in records:
        length, _, text = record.partition(":")
        if int(length) != len(text):
            break
        texts.append(text)
    #: end
    return texts
