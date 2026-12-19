def may_access(file, user, groups, wish):
    """Returns whether a user with these groups may use the file in this way."""
    mode, owner, group = file
    #: begin
    if user == owner:
        rights = mode >> 6
    elif group in groups:
        rights = mode >> 3
    else:
        rights = mode
    return rights & wish != 0
    #: end
