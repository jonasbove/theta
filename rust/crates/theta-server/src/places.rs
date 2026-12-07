//! `GET /api/v1/places/areas/{token}/shape`: the OUTLINE of an AREA (a
//! region, a kommune or a postnummer), for the map. From
//! `backend/src/routes/v1/places.ts` (that one route) and `areaShape` in
//! `backend/src/modules/places/areas.ts`.
//!
//! An AREA TOKEN is a key of the original's `boundaries.json`
//! (`region:1084`, `kommune:0101`, `postnummer:8000`). That file is compiled
//! in from where the original keeps it, so there is no copy to drift:
//! `tests/places.rs` has the original answer every token and compares.
//!
//! The answer is public data and does not depend on who asks, but the
//! request is still somebody's: `request::answer` resolves the session and
//! counts the request before this handler, as for every wired route (the
//! original does both on every route), and a 404 is phrased in the caller's
//! language.

use std::collections::HashMap;
use std::sync::OnceLock;

use axum::http::{HeaderValue, header};
use axum::response::Response;
use serde::{Deserialize, Serialize, Serializer};

use crate::Error;
use crate::groups::MAX_SAFE_INTEGER;
use crate::problem::{Problem, ok};
use crate::request::Caller;

const BOUNDARIES: &str = include_str!("../../../../backend/src/modules/places/boundaries.json");

/// `SHAPE_CACHE`: the shapes change with a deploy, not with time.
const SHAPE_CACHE: HeaderValue = HeaderValue::from_static("public, max-age=604800");

/// One entry of the dataset. `bbox` and `polys` are GeoJSON `[lng, lat]`.
/// The entry's inner point (`c`) is not read yet: nothing ported uses it.
#[derive(Deserialize)]
struct Boundary {
    bbox: [f64; 4],
    polys: Vec<Vec<Vec<[f64; 2]>>>,
}

/// The areas that have a shape, by token.
pub struct Areas {
    boundaries: HashMap<String, Boundary>,
}

/// An area's outline as the operation answers it (`AreaShape` in the
/// document): the box as `[[south, west], [north, east]]`, and the polygons
/// as rings of `[lat, lng]`.
#[derive(Debug, Serialize)]
pub struct AreaShape {
    bbox: [[JsNumber; 2]; 2],
    polygons: Vec<Vec<Vec<[JsNumber; 2]>>>,
}

/// A number written the way `JSON.stringify` writes it: a whole value has no
/// fraction (`9`, where serde_json would write `9.0`). The rest of the
/// dataset is a few decimals of a degree, which both write alike; the two
/// part ways for magnitudes this data does not hold (below about 1e-5, and
/// from 1e21), and `tests/places.rs` fails if the dataset ever holds one.
#[derive(Debug, Clone, Copy, PartialEq)]
struct JsNumber(f64);

impl Serialize for JsNumber {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // Up to `Number.MAX_SAFE_INTEGER` every whole `f64` is an `i64`, and
        // the cast is exact; `-0` becomes `0`, as JavaScript writes it.
        #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
        if self.0.fract() == 0.0 && self.0.abs() <= MAX_SAFE_INTEGER as f64 {
            serializer.serialize_i64(self.0 as i64)
        } else {
            serializer.serialize_f64(self.0)
        }
    }
}

/// `Math.round(n * 1e4) / 1e4`: four decimals, about 10 m. `Math.round`
/// takes a tie towards positive infinity, which `f64::round` does not.
fn round4(n: f64) -> JsNumber {
    let scaled = n * 1e4;
    let floor = scaled.floor();
    let rounded = if scaled - floor >= 0.5 {
        floor + 1.0
    } else {
        floor
    };
    JsNumber(rounded / 1e4)
}

impl Areas {
    /// The dataset the original ships, parsed once.
    pub fn committed() -> Result<&'static Self, Error> {
        static COMMITTED: OnceLock<Result<Areas, String>> = OnceLock::new();
        COMMITTED
            .get_or_init(|| Self::parse(BOUNDARIES))
            .as_ref()
            .map_err(|why| Error::Config(format!("boundaries.json: {why}")))
    }

    fn parse(text: &str) -> Result<Self, String> {
        serde_json::from_str(text)
            .map(|boundaries| Self { boundaries })
            .map_err(|error| error.to_string())
    }

    /// Every token that has a shape, in no particular order.
    pub fn tokens(&self) -> impl Iterator<Item = &str> {
        self.boundaries.keys().map(String::as_str)
    }

    /// `areaShape`. `None` for `land:dk` and any token without a shape (an
    /// unknown one, and the Copenhagen postnumre the dataset leaves out).
    pub fn shape(&self, token: &str) -> Option<AreaShape> {
        let boundary = self.boundaries.get(token)?;
        let [west, south, east, north] = boundary.bbox.map(JsNumber);
        Some(AreaShape {
            bbox: [[south, west], [north, east]],
            polygons: boundary
                .polys
                .iter()
                .map(|polygon| {
                    polygon
                        .iter()
                        .map(|ring| {
                            ring.iter()
                                .map(|&[lng, lat]| [round4(lat), round4(lng)])
                                .collect()
                        })
                        .collect()
                })
                .collect(),
        })
    }
}

/// The whole operation. `token` is the DECODED `{token}` path segment;
/// `caller` is who `request::answer` let in.
pub async fn get_shape(caller: Caller, token: &str) -> Result<Response, Error> {
    let Some(shape) = Areas::committed()?.shape(token) else {
        return Ok(Problem::NotFound.into_response(caller.locale, &caller.request_id));
    };
    let mut response = ok(shape, &caller.request_id);
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, SHAPE_CACHE);
    Ok(response)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn written(n: JsNumber) -> String {
        serde_json::to_string(&n).unwrap()
    }

    #[test]
    fn a_number_is_written_as_javascript_writes_it() {
        assert_eq!(written(JsNumber(9.0)), "9");
        assert_eq!(written(JsNumber(-0.0)), "0");
        assert_eq!(written(JsNumber(55.7212)), "55.7212");
        assert_eq!(written(JsNumber(12.45304)), "12.45304");
        assert_eq!(written(JsNumber(-51.5)), "-51.5");
    }

    #[test]
    fn four_decimals_with_a_tie_towards_positive_infinity() {
        assert_eq!(round4(55.72122), JsNumber(55.7212));
        assert_eq!(round4(55.72128), JsNumber(55.7213));
        assert_eq!(round4(8.99996), JsNumber(9.0));
        // `Math.round(-2.5)` is -2 and `Math.round(2.5)` is 3.
        assert_eq!(round4(-0.00025), JsNumber(-0.0002));
        assert_eq!(round4(0.00025), JsNumber(0.0003));
        assert_eq!(written(round4(-0.00001)), "0");
    }

    #[test]
    fn a_shape_is_the_box_turned_and_the_rings_rounded() {
        let areas = Areas::parse(
            r#"{"kommune:0001":{"bbox":[12.45304,55.61309,12.7339,55.73153],"c":[55.7,12.5],
                "polys":[[[[12.66678,55.72122],[12.99996,55.99995],[12.66678,55.72122]]]]}}"#,
        )
        .unwrap();
        assert_eq!(
            serde_json::to_string(&areas.shape("kommune:0001")).unwrap(),
            r#"{"bbox":[[55.61309,12.45304],[55.73153,12.7339]],"polygons":[[[[55.7212,12.6668],[56,13],[55.7212,12.6668]]]]}"#
        );
        assert!(areas.shape("kommune:0002").is_none());
        assert!(areas.shape("").is_none());
    }

    #[test]
    fn the_dataset_has_the_three_tiers_and_not_the_country() {
        let areas = Areas::committed().unwrap();
        for tier in ["region:", "kommune:", "postnummer:"] {
            assert!(
                areas.tokens().any(|token| token.starts_with(tier)),
                "{tier}"
            );
        }
        assert!(areas.shape("land:dk").is_none());
        // A key of every JavaScript object, and not an area.
        assert!(areas.shape("constructor").is_none());
        assert!(Areas::parse("[]").is_err());
    }
}
