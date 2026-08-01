/// Returns the correlation of a sequence of `f64` values.
///
/// Empty input returns `None`.
///
/// # Example
/// ```
/// use rustats::primary::correlation;
///
/// let values_x = [1.0, 2.0, 3.0];
/// let values_y = [4.0, 5.0, 6.0];
/// let r = correlation(&values_x, &values_y);
/// assert_eq!(r, Some(1.0));
/// ```
use super::{covariance, std_deviation};

pub fn correlation(x: &[f64], y: &[f64]) -> Option<f64> {

    if x.len() != y.len(){
        return None;
    }

    if x.len() < 2 {
            return None;
    }

    let cov = covariance(x, y)?;
    let std_x = std_deviation(x)?;
    let std_y = std_deviation(y)?;

    if std_x == 0.0 || std_y == 0.0 {
        return None;
    }

    Some(cov / (std_x*std_y))

}
    

