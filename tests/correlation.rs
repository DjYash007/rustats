use rustats::primary::correlation;

fn approx_eq(left: f64, right: f64, epsilon: f64) -> bool {
    (left - right).abs() <= epsilon
}

#[test]
fn correlation_empty_returns_none() {
    // Correlation requires at least 2 values in each input (denominator is n-1)
    assert_eq!(correlation(&[], &[]), None);
}

#[test]
fn correlation_different_lengths(){
    //Correlational requires both input arrays to have the same length
    let values_x = [1.0, 2.0, 3.0];
    let values_y = [2.0, 3.0];
    assert_eq!(correlation(&values_x, &values_y),None);
}

#[test]
fn correlation_single_element_returns_none() {
// Correlation requires at least two observations.
assert_eq!(correlation(&[5.0], &[9.0]), None);
}

#[test]
fn correlation_zero_std_x_returns_none() {
    // Correlation requires the std deviation of x to be non zero
    assert_eq!(correlation(&[4.0, 4.0, 4.0], &[1.0, 2.0, 3.0]), None);
}

#[test]
fn correlation_zero_std_y_returns_none() {
    // Correlation requires the std deviation of y to be non zero
    assert_eq!(correlation(&[1.0, 2.0 , 3.0], &[4.0, 4.0, 4.0]), None);
}

#[test]
fn correlation_two_identical_sample_arrays() {
    // Identical arrays have perfect positive linear correlation
    let values_x = [1.0, 2.0, 3.0, 4.0];
    let values_y = [1.0, 2.0, 3.0, 4.0];
    let r = correlation(&values_x, &values_y).expect("two or more values should return Some");
    assert!(approx_eq(r, 1.0, 1e-12));
}

#[test]
fn correlation_smallest_valid_input() {
    // covariance = 0.5, std_x = sqrt(0.5), std_y = sqrt(0.5), correlation = 0.5 / (sqrt(0.5)*sqrt(0.5)) 
    let values_x = [1.0, 2.0];
    let values_y = [3.0, 4.0];
    let r = correlation(&values_x, &values_y).expect("two or more values should return Some");
    assert!(approx_eq(r, 1.0, 1e-12));
}

#[test]
fn correlation_multiple_values() {
    //correlation should be exactly 1.0
    let values_x = [1.0, 2.0, 3.0, 4.0, 5.0];
    let values_y = [5.0, 6.0, 7.0, 8.0, 9.0];
    let r = correlation(&values_x, &values_y).expect("non-empty input should return Some");
    assert!(approx_eq(r, 1.0, 1e-12));
}

#[test]
fn correlation_with_negative_values() {
    // Both variables increase together, so the correlation is 1.0
    let values_x = [-2.0, -1.0, 1.0, 2.0];
    let values_y = [-4.0, -2.0, 2.0, 4.0];
    let r = correlation(&values_x, &values_y).expect("non-empty input should return Some");
    assert!(approx_eq(r, 1.0, 1e-12));
}

#[test]
fn correlation_with_decimals() {
    // Decimal values preserve a perfect positive linear relationship
    let values_x = [0.5, 1.5, 2.5, 3.5];
    let values_y = [0.5, 1.5, 2.5, 3.5];
    let r = correlation(&values_x, &values_y).expect("non-empty input should return Some");
    assert!(approx_eq(r, 1.0, 1e-12));
}

#[test]
fn correlation_negative() {
    // When one variable increases while the other decreases linearly, the correlation is 1.0
    let values_x = [-10.0, 0.0, 10.0, 5.0, -5.0];
    let values_y = [10.0, 0.0, -10.0, -5.0, 5.0];
    let r = correlation(&values_x, &values_y).expect("non-empty input should return Some");
    dbg!(r);
    assert!(approx_eq(r, -1.0, 1e-12));
}

#[test]
fn correlation_positive() {
    // 
    let values_x = [-10.0, 0.0, 10.0, 5.0, -5.0];
    let values_y = [-10.0, 0.0, 10.0, 5.0, -5.0];
    let r = correlation(&values_x, &values_y).expect("non-empty input should return Some");
    assert!(approx_eq(r, 1.0, 1e-12));

}

#[test]
fn correlation_zero() {
// These inputs have zero linear relationship.
let values_x = [-1.0, 1.0, -1.0, 1.0];
let values_y = [-1.0, -1.0, 1.0, 1.0];

let r = correlation(&values_x, &values_y)
.expect("valid input should return Some");

assert!(approx_eq(r, 0.0, 1e-12));
}