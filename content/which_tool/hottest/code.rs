/// Returns the highest temperature of each period of `days` days in a row.
fn hottest(temperatures: &[i32], days: usize) -> Vec<i32> {
    //: begin
    // The positions of days that can still become the hottest one. They get colder and colder.
    let mut candidates: VecDeque<usize> = VecDeque::new();
    let mut result = Vec::new();
    for (day, &temperature) in temperatures.iter().enumerate() {
        let is_colder = |&other: &usize| temperatures[other] <= temperature;
        while candidates.back().is_some_and(is_colder) {
            candidates.pop_back();
        }
        candidates.push_back(day);
        if candidates[0] + days == day {
            candidates.pop_front();
        }
        if day + 1 >= days {
            result.push(temperatures[candidates[0]]);
        }
    }
    result
    //: end
}
