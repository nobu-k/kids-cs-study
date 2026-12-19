type Point = tuple[float, float]


def nearest_center(centers: list[Point], point: Point) -> int:
    """Returns the position of the center that is closest to the point."""
    #: begin
    def distance(i: int) -> float:
        return (centers[i][0] - point[0]) ** 2 + (centers[i][1] - point[1]) ** 2

    return min(range(len(centers)), key=distance)
    #: end
