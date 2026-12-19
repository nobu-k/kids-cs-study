def power_program() -> str:
    """Returns a program with a function power(base, n)."""
    #: begin
    return """
    function power(base, n) {
        if n == 0 {
            result = 1
        } else {
            half = power(base, n / 2)
            result = half * half
            if n % 2 == 1 { result = result * base }
        }
    }
    """
    #: end
