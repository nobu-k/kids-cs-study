def serve_order(requests, head):
    """Returns the requests in the order in which the arm reaches them."""
    #: begin
    above = sorted(track for track in requests if track >= head)
    below = sorted((track for track in requests if track < head), reverse=True)
    return above + below
    #: end
