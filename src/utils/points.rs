const MAX_POINTS: usize = 1000;
/// Calculates the points awarded based on the time taken to answer.
///
/// The function takes the expected time to answer and the actual time taken as input.
/// If the answer is given within 0.5 seconds, the maximum points are awarded.
/// Otherwise, the points are calculated based on a linear scale, decreasing as the
/// time taken approaches the expected time.
///
/// See: https://support.kahoot.com/hc/en-us/articles/115002303908-How-points-work
///
/// # Arguments
///
/// * `time_to_answer`: The time to answer (upper limit) for the question (in seconds).
/// * `time_taken_to_answer`: The actual time taken to answer the question by the client (in seconds).
///
/// # Returns
///
/// The number of points awarded.
pub fn points_eval(time_to_answer: u8, time_taken_to_answer: f64) -> usize {
    if time_taken_to_answer <= 0.5 {
        return MAX_POINTS;
    }
    let time_to_answer_f64 = time_to_answer as f64;
    if time_taken_to_answer > time_to_answer_f64 {
        // should not happend (probably)
        return 0;
    }

    (MAX_POINTS as f64 * (1.0 - time_taken_to_answer / (2.0 * time_to_answer_f64))).round() as usize
}

#[cfg(test)]
mod tests {
    use super::{points_eval, MAX_POINTS};

    #[test]
    fn test_points_eval() {
        assert_eq!(points_eval(10, 0.5), MAX_POINTS);
        assert_eq!(points_eval(10, 2.5), 875);
        assert_eq!(points_eval(10, 5.0), 750);
        assert_eq!(points_eval(10, 7.5), 625);
        assert_eq!(points_eval(10, 10.0), 500);
        assert_eq!(points_eval(20, 5.0), 875);
        assert_eq!(points_eval(20, 10.0), 750);
        assert_eq!(points_eval(30, 15.0), 750);
        assert_eq!(points_eval(30, 30.0), 500);
        assert_eq!(points_eval(30, 0.1), MAX_POINTS);
        assert_eq!(points_eval(30, 45.0), 0);
    }
}
