def join(customers: list[Customer], orders: list[Order]) -> list[tuple[str, int]]:
    """Returns the name of the customer and the price for each order."""
    #: begin
    names = {customer.id: customer.name for customer in customers}
    result = []
    for order in orders:
        if order.customer in names:
            result.append((names[order.customer], order.price))
    return result
    #: end
