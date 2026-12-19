/// Returns how many seconds the program needs for `photos` photos.
fn waiting_time(seconds_for_1000: f64, seconds_for_2000: f64, photos: usize) -> f64 {
    //: begin
    let factor = seconds_for_2000 / seconds_for_1000;
    let mut size = 1000;
    let mut seconds = seconds_for_1000;
    while size < photos {
        size *= 2;
        seconds *= factor;
    }
    seconds
    //: end
}
