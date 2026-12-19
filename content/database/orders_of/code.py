def orders_of(orders: list[Order], customer: int) -> list[Order]:
    """Returns all orders of this customer."""
    #: begin
    return [order for order in orders if order.customer == customer]
    #: end
