def merge_runs(runs: list[list[int]]) -> list[int]:
    """Merges sorted runs into one sorted list."""
    merged = []
    fronts = [0] * len(runs)
    #: begin
    while len(merged) < sum(len(run) for run in runs):
        open_runs = [r for r in range(len(runs)) if fronts[r] < len(runs[r])]
        best = min(open_runs, key=lambda r: runs[r][fronts[r]])
        merged.append(runs[best][fronts[best]])
        fronts[best] += 1
    #: end
    return merged
