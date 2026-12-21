use std::f64::consts::PI;

use serde_json::{Value, json};

use crate::common::{
    PlanError, Step, boolean, box_step, cylinder_step, field, integer, number, round,
};
use crate::presets::{self, Tube};

pub const BODIES: [&str; 4] = [
    "Centering ring 1",
    "Centering ring 2",
    "Centering ring 3",
    "Centering ring 4",
];

const GAP: f64 = 5.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub tube: Tube,
    pub motor_tube_od: f64,
    pub inner_d: f64,
    pub outer_d: f64,
    pub thickness: f64,
    pub holes: u32,
    pub hole_d: f64,
    pub hole_r: f64,
    pub notch: Option<(f64, f64)>,
    pub count: u32,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let motor_tube_od = presets::motor(params)?;
    let tube = presets::tube(params, "bt-50")?;
    let inner_clearance = number(params, "inner_clearance", 0.3, (0.0, 2.0))?;
    let outer_clearance = number(params, "outer_clearance", 0.3, (0.0, 2.0))?;
    let thickness = number(params, "thickness", 3.0, (1.0, 20.0))?;
    let holes = integer(params, "holes", 0, (0, 12))?;
    let engine_hook = boolean(params, "engine_hook", true)?;
    let notch_width = number(params, "notch_width", 3.0, (1.0, 10.0))?;
    let notch_depth = number(params, "notch_depth", 1.0, (0.3, 5.0))?;
    let count = integer(params, "count", 1, (1, 4))?;

    let inner_d = motor_tube_od + inner_clearance;
    let outer_d = tube.id - outer_clearance;
    let (ri, ro) = (inner_d / 2.0, outer_d / 2.0);
    let width = ro - ri;
    if width < 1.0 {
        return Err(field(
            "motor",
            format!(
                "this motor tube ({:.2} mm) leaves less than 1 mm of ring inside the body tube ({:.2} mm inside)",
                motor_tube_od, tube.id
            ),
        ));
    }
    let notch = if engine_hook {
        if notch_depth > width - 1.0 {
            return Err(field(
                "notch_depth",
                format!(
                    "must leave at least 1 mm of ring: at most {:.2} mm here",
                    width - 1.0
                ),
            ));
        }
        if notch_width >= inner_d {
            return Err(field("notch_width", "must be narrower than the motor tube"));
        }
        Some((notch_width, notch_depth))
    } else {
        None
    };
    let (mut hole_d, mut hole_r) = (0.0, 0.0);
    if holes > 0 {
        let margin = (0.15 * width).max(0.8);
        let start = ri + notch.map_or(0.0, |(_, d)| d) + margin;
        hole_d = ro - margin - start;
        hole_r = start + hole_d / 2.0;
        if hole_d < 1.5 {
            return Err(field(
                "holes",
                "this ring is too narrow for lightening holes; set holes to 0",
            ));
        }
        let pitch = 2.0 * hole_r * (PI / f64::from(holes)).sin();
        if pitch < hole_d + margin {
            return Err(field(
                "holes",
                "too many lightening holes for this ring: they would run into each other",
            ));
        }
    }
    Ok(Request {
        tube,
        motor_tube_od,
        inner_d,
        outer_d,
        thickness,
        holes,
        hole_d,
        hole_r,
        notch,
        count,
    })
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let ro = r.outer_d / 2.0;
    let ri = r.inner_d / 2.0;
    let mut out = Vec::new();
    for k in 0..r.count {
        let part = k as usize;
        let name = BODIES.get(part).copied().unwrap_or(BODIES[0]);
        let cx = round(origin_x + ro + f64::from(k) * (r.outer_d + GAP));
        let cy = round(ro);
        out.push(cylinder_step(
            part,
            true,
            Some(name),
            [cx, cy, 0.0],
            r.outer_d,
            r.thickness,
            None,
        ));
        out.push(cylinder_step(
            part,
            false,
            None,
            [cx, cy, -1.0],
            r.inner_d,
            r.thickness + 2.0,
            Some("cut"),
        ));
        if let Some((w, d)) = r.notch {
            out.push(box_step(
                part,
                false,
                None,
                [cx + ri - 1.0, cy - w / 2.0, -1.0],
                [1.0 + d, w, r.thickness + 2.0],
                Some("cut"),
            ));
        }
        for h in 0..r.holes {
            let a = 2.0 * PI * (f64::from(h) + 0.5) / f64::from(r.holes);
            out.push(cylinder_step(
                part,
                false,
                None,
                [cx + r.hole_r * a.cos(), cy + r.hole_r * a.sin(), -1.0],
                r.hole_d,
                r.thickness + 2.0,
                Some("cut"),
            ));
        }
    }
    out
}

/// The volume of one ring.
pub fn volume(r: &Request) -> f64 {
    let (ro, ri) = (r.outer_d / 2.0, r.inner_d / 2.0);
    let mut area = PI * (ro * ro - ri * ri);
    area -= f64::from(r.holes) * PI * r.hole_d * r.hole_d / 4.0;
    if let Some((w, d)) = r.notch {
        let a = w / 2.0;
        area -= w * (ri + d) - (a * (ri * ri - a * a).sqrt() + ri * ri * (a / ri).asin());
    }
    area * r.thickness
}

pub fn reply(r: &Request, bodies: &[String]) -> Value {
    json!({
        "bodies": bodies,
        "inner_diameter": round(r.inner_d),
        "outer_diameter": round(r.outer_d),
        "motor_tube_od": round(r.motor_tube_od),
        "body_tube_id": round(r.tube.id),
        "thickness": round(r.thickness),
        "holes": r.holes,
        "hole_diameter": round(r.hole_d),
        "engine_hook_notch": r.notch.is_some(),
        "volume_mm3": (volume(r) * 100.0).round() / 100.0,
        "notes": ["Print flat. Check the fit on your own tubes and change the clearances if needed."],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn err(p: Value) -> &'static str {
        match request(&p) {
            Err(PlanError::Field { field, .. }) => field,
            Ok(_) => panic!("{p} should fail"),
        }
    }

    #[test]
    fn defaults_18mm_in_bt50() {
        let r = request(&json!({})).unwrap();
        assert!((r.inner_d - (18.6944 + 0.3)).abs() < 1e-9);
        assert!((r.outer_d - (24.13 - 0.3)).abs() < 1e-9);
        let s = steps(&r, 0.0);
        assert_eq!(s.len(), 3);
        assert!(s[0].creates);
        let plain = PI * ((r.outer_d / 2.0).powi(2) - (r.inner_d / 2.0).powi(2)) * 3.0;
        let v = volume(&r);
        assert!(v < plain && v > plain - 3.0 * 2.0 * 3.0 * 1.5);
    }

    #[test]
    fn lightening_holes_and_several_rings() {
        let r = request(&json!({"motor": "24", "tube": "bt-80", "holes": 6, "count": 2})).unwrap();
        assert!(r.hole_d > 5.0);
        let s = steps(&r, 0.0);
        assert_eq!(s.iter().filter(|s| s.creates).count(), 2);
        assert_eq!(s.len(), 2 * (3 + 6));
        // The holes stay clear of the notch and of the outside.
        assert!(r.hole_r - r.hole_d / 2.0 > r.inner_d / 2.0 + 1.0);
        assert!(r.hole_r + r.hole_d / 2.0 < r.outer_d / 2.0);
    }

    #[test]
    fn bad_values() {
        assert_eq!(err(json!({"motor": "29", "tube": "bt-50"})), "motor");
        assert_eq!(err(json!({"holes": 4})), "holes");
        assert_eq!(
            err(json!({"motor": "13", "tube": "bt-80", "holes": 12})),
            "holes"
        );
        assert_eq!(err(json!({"notch_depth": 3.0})), "notch_depth");
        assert_eq!(err(json!({"holes": 2.5})), "holes");
        assert_eq!(err(json!({"count": 5})), "count");
        assert_eq!(err(json!({"thickness": 0.0})), "thickness");
        assert_eq!(err(json!("x")), "params");
    }

    #[test]
    fn custom_motor_tube() {
        let r = request(&json!({"motor": "custom", "motor_tube_od": 20.0, "inner_clearance": 0.0, "engine_hook": false})).unwrap();
        assert_eq!(r.inner_d, 20.0);
        assert!(r.notch.is_none());
        assert_eq!(steps(&r, 0.0).len(), 2);
    }
}
