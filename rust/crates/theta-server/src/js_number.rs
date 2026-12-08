//! A double written the way `JSON.stringify` writes it.

use serde::{Serialize, Serializer};

/// A number written the way `JSON.stringify` writes it: a whole value has no
/// fraction (`9`, where serde_json would write `9.0`), and `-0` is `0`. Other
/// values are written alike by both for the magnitudes the port meets (a few
/// decimals of a degree); the two part ways below about 1e-5 and from 1e21.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JsNumber(pub f64);

impl Serialize for JsNumber {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // 2^53: below it every whole double is an exact integer, so the cast
        // is exact.
        if self.0.fract() == 0.0 && self.0.abs() < 9_007_199_254_740_992.0 {
            #[allow(clippy::cast_possible_truncation)]
            return serializer.serialize_i64(self.0 as i64);
        }
        serializer.serialize_f64(self.0)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn written(n: f64) -> String {
        serde_json::to_string(&JsNumber(n)).unwrap()
    }

    #[test]
    fn a_number_is_written_as_javascript_writes_it() {
        assert_eq!(written(9.0), "9");
        assert_eq!(written(-0.0), "0");
        assert_eq!(written(55.7212), "55.7212");
        assert_eq!(written(12.45304), "12.45304");
        assert_eq!(written(-51.5), "-51.5");
    }
}
