def write_page(tables, process, page, free_frame):
    """Returns the tables after a process has written to one of its pages."""
    tables = [list(table) for table in tables]
    #: begin
    frame = tables[process][page]
    users = sum(table.count(frame) for table in tables)
    if users > 1:
        tables[process][page] = free_frame
    #: end
    return tables
