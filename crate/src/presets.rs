use serde_json::Value;

use crate::common::{PlanError, choice, field, number};

/// Body tube sizes: the commonly published outside and inside diameters of the "BT" series,
/// in inches, converted to mm. Users check the fit on their own tubes.
const TUBE_SIZES: &[(&str, f64, f64)] = &[
    ("bt-5", 0.544, 0.518),
    ("bt-20", 0.736, 0.710),
    ("bt-50", 0.976, 0.950),
    ("bt-55", 1.325, 1.283),
    ("bt-60", 1.637, 1.595),
    ("bt-70", 2.217, 2.175),
    ("bt-80", 2.600, 2.558),
];

pub const TUBES: &[&str] = &[
    "bt-5", "bt-20", "bt-50", "bt-55", "bt-60", "bt-70", "bt-80", "custom",
];

/// Motor sizes and the outside diameter (inches) of the motor tube that usually holds them.
const MOTOR_SIZES: &[(&str, f64)] = &[("13", 0.544), ("18", 0.736), ("24", 0.976), ("29", 1.210)];

pub const MOTORS: &[&str] = &["13", "18", "24", "29", "custom"];

const INCH: f64 = 25.4;
const OD_RANGE: (f64, f64) = (5.0, 300.0);

/// A body tube's (outside, inside) diameter in mm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tube {
    pub od: f64,
    pub id: f64,
}

pub fn tube_size(preset: &str) -> Option<Tube> {
    TUBE_SIZES
        .iter()
        .find(|(name, _, _)| *name == preset)
        .map(|(_, od, id)| Tube {
            od: od * INCH,
            id: id * INCH,
        })
}

pub fn motor_tube_od(preset: &str) -> Option<f64> {
    MOTOR_SIZES
        .iter()
        .find(|(name, _)| *name == preset)
        .map(|(_, od)| od * INCH)
}

/// Reads `tube` and, for `custom`, `tube_od` and `tube_id`.
pub fn tube(params: &Value, default: &str) -> Result<Tube, PlanError> {
    let preset = choice(params, "tube", default, TUBES)?;
    let od = number(params, "tube_od", 24.79, OD_RANGE)?;
    let id = number(params, "tube_id", 24.13, (3.0, 299.0))?;
    if let Some(t) = tube_size(&preset) {
        return Ok(t);
    }
    if id >= od - 0.05 {
        return Err(field(
            "tube_id",
            "must be smaller than the tube's outside diameter",
        ));
    }
    Ok(Tube { od, id })
}

/// Reads `motor` and, for `custom`, `motor_tube_od`: the motor tube's outside diameter.
pub fn motor(params: &Value) -> Result<f64, PlanError> {
    let preset = choice(params, "motor", "18", MOTORS)?;
    let od = number(params, "motor_tube_od", 18.69, (5.0, 200.0))?;
    Ok(motor_tube_od(&preset).unwrap_or(od))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn bt_sizes_are_converted_from_inches() {
        let t = tube_size("bt-50").unwrap();
        assert!((t.od - 24.7904).abs() < 1e-9);
        assert!((t.id - 24.13).abs() < 1e-9);
        let t = tube_size("bt-80").unwrap();
        assert!((t.od - 66.04).abs() < 1e-9);
        for name in TUBES.iter().filter(|n| **n != "custom") {
            let t = tube_size(name).unwrap();
            assert!(t.id < t.od, "{name}");
        }
        assert!(tube_size("custom").is_none());
    }

    #[test]
    fn custom_tube_needs_id_below_od() {
        let t = tube(
            &json!({"tube": "custom", "tube_od": 40.0, "tube_id": 38.0}),
            "bt-50",
        )
        .unwrap();
        assert_eq!(t, Tube { od: 40.0, id: 38.0 });
        assert!(
            tube(
                &json!({"tube": "custom", "tube_od": 40.0, "tube_id": 40.0}),
                "bt-50"
            )
            .is_err()
        );
        assert!(tube(&json!({"tube": "bt-99"}), "bt-50").is_err());
        assert!(tube(&json!({"tube": "custom", "tube_od": "x"}), "bt-50").is_err());
    }

    #[test]
    fn motor_presets() {
        assert!((motor(&json!({"motor": "18"})).unwrap() - 18.6944).abs() < 1e-9);
        assert!((motor(&json!({"motor": "29"})).unwrap() - 30.734).abs() < 1e-9);
        assert_eq!(
            motor(&json!({"motor": "custom", "motor_tube_od": 20.0})).unwrap(),
            20.0
        );
        assert!(motor(&json!({"motor": "38"})).is_err());
    }
}
