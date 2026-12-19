def count_results() -> Counter[int]:
    """Returns how many orders lead to each result."""
    #: begin
    return Counter(run_order(order) for order in all_orders(3, 3))
    #: end
