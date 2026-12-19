/// Returns when all tasks are done, if each free worker takes the next one.
fn finish_time(tasks: &[u32], workers: usize) -> u32 {
    //: begin
    let mut busy_until = vec![0; workers];
    for task in tasks {
        let worker = (0..workers)
            .min_by_key(|&worker| busy_until[worker])
            .unwrap();
        busy_until[worker] += task;
    }
    *busy_until.iter().max().unwrap()
    //: end
}
