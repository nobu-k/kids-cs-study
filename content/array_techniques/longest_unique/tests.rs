#[track_caller]
fn check(songs: &[u32], expected: usize) {
    check_equal(
        &format!("longest_unique(&{songs:?})"),
        longest_unique(songs),
        expected,
    );
}

fn test_all_different() {
    check(&[4, 2, 9], 3);
}

fn test_one_repetition() {
    check(&[1, 2, 3, 1, 4], 4);
}

fn test_the_longest_part_is_at_the_end() {
    check(&[1, 2, 3, 3, 1, 2, 4, 5], 5);
}

fn test_the_longest_part_is_at_the_beginning() {
    check(&[1, 2, 3, 4, 4, 1], 4);
}

fn test_always_the_same_song() {
    check(&[5, 5, 5], 1);
}

fn test_a_song_that_has_left_already() {
    check(&[1, 2, 2, 1], 2);
}

fn test_no_songs() {
    check(&[], 0);
}

fn test_many_songs() {
    let songs: Vec<u32> = (0..50_000).map(|i| i % 5000).collect();
    check_fast("50000 songs", || {
        std::hint::black_box(longest_unique(&songs));
    });
    check_equal(
        "the longest part, if the same 5000 songs are repeated",
        longest_unique(&songs),
        5000,
    );
}

fn main() {
    run_tests![
        test_all_different,
        test_one_repetition,
        test_the_longest_part_is_at_the_end,
        test_the_longest_part_is_at_the_beginning,
        test_always_the_same_song,
        test_a_song_that_has_left_already,
        test_no_songs,
        test_many_songs,
    ];
}
