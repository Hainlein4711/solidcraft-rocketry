use std::f64::consts::PI;

use serde_json::{Value, json};

use crate::common::{
    NO_BODY, PlanError, SKETCH_CREATE, Step, boolean, box_step, choice, field, number, round,
    sketch_ref,
};
use crate::presets::{self, Tube};
use crate::profile::{self, Curve, Nose, Pt, Shape};

pub const BODY: &str = "Nose cone";

pub const SHAPES: &[&str] = &[
    "ogive",
    "conical",
    "elliptical",
    "parabolic",
    "power",
    "von-karman",
    "lv-haack",
];

/// Points the outer and inner curves are sampled at for the sketch.
const SKETCH_SAMPLES: usize = 32;
/// Points for the volume in the reply.
const VOLUME_SAMPLES: usize = 600;

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub shape_name: String,
    pub tube: Tube,
    pub nose: Nose,
    pub clearance: f64,
    pub wall: f64,
    pub shock_cord: bool,
    pub tip_radius: f64,
    pub notes: Vec<String>,
}

pub fn shape(params: &Value) -> Result<(String, Shape), PlanError> {
    let name = choice(params, "shape", "ogive", SHAPES)?;
    let k = number(params, "parabolic_k", 0.75, (0.0, 1.0))?;
    let n = number(params, "power_n", 0.5, (0.3, 1.0))?;
    let shape = match name.as_str() {
        "conical" => Shape::Conical,
        "elliptical" => Shape::Elliptical,
        "parabolic" => Shape::Parabolic(k),
        "power" => Shape::Power(n),
        "von-karman" => Shape::Haack(0.0),
        "lv-haack" => Shape::Haack(1.0 / 3.0),
        _ => Shape::Ogive,
    };
    Ok((name, shape))
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let (shape_name, shape) = shape(params)?;
    let tube = presets::tube(params, "bt-50")?;
    let len = number(params, "length", 75.0, (10.0, 600.0))?;
    let shoulder_len = number(params, "shoulder_length", 20.0, (5.0, 300.0))?;
    let clearance = number(params, "clearance", 0.3, (0.0, 2.0))?;
    let hollow = boolean(params, "hollow", true)?;
    let wall = number(params, "wall", 1.6, (0.8, 10.0))?;
    let shock_cord = boolean(params, "shock_cord", true)?;
    let tip_radius = number(params, "tip_radius", 0.0, (0.0, 50.0))?;

    let r = tube.od / 2.0;
    let shoulder_r = (tube.id - clearance) / 2.0;
    if len < r * 2.0 * 0.5 {
        return Err(field(
            "length",
            format!(
                "must be at least half the tube's outside diameter ({:.1} mm)",
                r
            ),
        ));
    }
    if shoulder_len > 2.0 * tube.id {
        return Err(field(
            "shoulder_length",
            format!(
                "is longer than allowed: at most twice the tube's inside diameter ({:.1} mm)",
                2.0 * tube.id
            ),
        ));
    }
    if shoulder_r - wall < 1.0 {
        return Err(field(
            "wall",
            format!(
                "is too thick: it must be at least 1 mm less than the shoulder's radius ({:.2} mm)",
                shoulder_r
            ),
        ));
    }
    let mut notes = vec![
        "Print it standing on the shoulder, tip up, without supports.".to_string(),
        "Check the shoulder's fit in your own tube; change the clearance if it is tight or loose."
            .to_string(),
    ];
    let mut cap = None;
    let mut applied = 0.0;
    if tip_radius > 0.0 {
        if tip_radius >= 0.5 * r {
            return Err(field(
                "tip_radius",
                format!("must be less than half the base radius ({:.2} mm)", 0.5 * r),
            ));
        }
        match profile::touch_point(shape, len, r, tip_radius) {
            profile::Touch::At(_) => {
                cap = profile::cap(shape, len, r, tip_radius);
                if cap.is_none() {
                    return Err(field("tip_radius", "cannot round this tip"));
                }
                applied = tip_radius;
            }
            profile::Touch::AlreadyRounder => notes.push(format!(
                "The {shape_name} tip is already rounder than {tip_radius} mm; it is left as it is."
            )),
            profile::Touch::Never => {
                return Err(field("tip_radius", "is too large for this nose"));
            }
        }
    }
    let nose = Nose {
        shape,
        len,
        r,
        shoulder_r,
        shoulder_len,
        wall: hollow.then_some(wall),
        cap,
    };
    if nose.profile(SKETCH_SAMPLES).is_none() {
        return Err(field(
            "wall",
            "leaves no hollow inside this nose; make the wall thinner or the nose longer",
        ));
    }
    if shock_cord {
        let bore = shoulder_r - wall;
        if !hollow {
            if bore < 2.5 {
                return Err(field(
                    "shock_cord",
                    "this shoulder is too narrow for a shock-cord pocket; turn it off or use a thinner wall",
                ));
            }
            // The pocket is a 45° cone up from the shoulder's bottom: it must stay a wall inside.
            let fits = (0..=50).all(|i| {
                let z = bore * f64::from(i) / 50.0;
                bore - z + 0.75 * wall <= nose.outer_radius_at(z) + 1e-9
            });
            if !fits {
                return Err(field(
                    "shock_cord",
                    "the shock-cord pocket does not fit in this nose; make it longer or hollow",
                ));
            }
        }
        notes.push("Tie the shock cord round the bar across the shoulder's opening.".to_string());
    }
    Ok(Request {
        shape_name,
        tube,
        nose,
        clearance,
        wall,
        shock_cord,
        tip_radius: applied,
        notes,
    })
}

fn xy(p: &Pt) -> [f64; 2] {
    [round(p.r), round(p.z)]
}

fn bar(r: &Request) -> (f64, f64, f64) {
    let t = r.wall;
    let b = bore(r);
    let w = (0.5 * b).clamp(2.5, 6.0);
    let h = (r.nose.shoulder_len - 1.0).min(3.0);
    let half = ((b + t / 2.0).powi(2) - (w / 2.0).powi(2)).max(0.0).sqrt();
    (w, h, half)
}

/// The radius of the shoulder's bore (hollow) or of the shock-cord pocket (solid).
fn bore(r: &Request) -> f64 {
    r.nose.shoulder_r - r.wall
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let reach = r.nose.r;
    let cx = round(origin_x + reach);
    let cy = round(reach);
    let s = sketch_ref(0);
    let mut out = vec![Step {
        command: SKETCH_CREATE,
        params: json!({
            "name": "Nose cone profile",
            "plane": {"origin": [cx, cy, 0.0], "x_dir": [1.0, 0.0, 0.0], "y_dir": [0.0, 0.0, 1.0]},
        }),
        part: NO_BODY,
        creates: false,
    }];
    for c in r.nose.profile(SKETCH_SAMPLES).unwrap_or_default() {
        let (command, params) = match c {
            Curve::Line(p) => (
                "sketch.line",
                json!({"sketch": s, "points": p.iter().map(xy).collect::<Vec<_>>()}),
            ),
            Curve::Spline(p) => (
                "sketch.spline.fit_point",
                json!({"sketch": s, "points": p.iter().map(xy).collect::<Vec<_>>()}),
            ),
            Curve::Arc(a, m, e) => (
                "sketch.arc.three_point",
                json!({"sketch": s, "start": xy(&a), "through": xy(&m), "end": xy(&e)}),
            ),
        };
        out.push(Step {
            command,
            params,
            part: NO_BODY,
            creates: false,
        });
    }
    out.push(Step {
        command: "sketch.finish",
        params: json!({}),
        part: NO_BODY,
        creates: false,
    });
    out.push(Step {
        command: "solid.revolve",
        params: json!({
            "sketch": s,
            "axis": "y",
            "angle": 360.0,
            "name": "Nose cone",
            "body_name": BODY,
        }),
        part: 0,
        creates: true,
    });
    if r.shock_cord {
        let b = bore(r);
        if r.nose.wall.is_none() {
            out.push(Step {
                command: "solid.cone",
                params: json!({
                    "base": [cx, cy, -1.0],
                    "radius": round(b + 1.0),
                    "top_radius": 0.0,
                    "height": round(b + 1.0),
                    "operation": "cut",
                    "name": "Shock-cord pocket",
                }),
                part: 0,
                creates: false,
            });
        }
        let (w, h, half) = bar(r);
        let mut bar_step = box_step(
            0,
            false,
            None,
            [cx - half, cy - w / 2.0, 0.0],
            [2.0 * half, w, h],
            Some("join"),
        );
        bar_step.params["name"] = json!("Shock-cord bar");
        out.push(bar_step);
    }
    out
}

/// The area of the band |y| <= w/2 of a circle of radius `rad`.
pub fn band_area(rad: f64, w: f64) -> f64 {
    if rad <= 0.0 {
        return 0.0;
    }
    let a = (w / 2.0).min(rad);
    2.0 * (a * (rad * rad - a * a).max(0.0).sqrt() + rad * rad * (a / rad).asin())
}

pub fn volume(r: &Request) -> f64 {
    let mut v = r
        .nose
        .profile(VOLUME_SAMPLES)
        .map(|p| profile::revolved_volume(&p))
        .unwrap_or(0.0);
    if r.shock_cord {
        let b = bore(r);
        let (w, h, _) = bar(r);
        if r.nose.wall.is_some() {
            v += h * band_area(b, w);
        } else {
            v -= PI * b * b * b / 3.0;
            let n = 400;
            let dz = h / f64::from(n);
            v += (0..n)
                .map(|i| band_area(b - (f64::from(i) + 0.5) * dz, w) * dz)
                .sum::<f64>();
        }
    }
    v
}

pub fn reply(r: &Request, body: &str) -> Value {
    let n = &r.nose;
    json!({
        "body": body,
        "shape": r.shape_name,
        "base_diameter": round(n.r * 2.0),
        "shoulder_diameter": round(n.shoulder_r * 2.0),
        "shoulder_length": round(n.shoulder_len),
        "nose_length": round(n.total_height() - n.shoulder_len),
        "total_length": round(n.total_height()),
        "hollow": n.wall.is_some(),
        "wall": n.wall.map(round),
        "bore_diameter": n.bore_r().map(|b| round(2.0 * b)),
        "tip_radius": round(r.tip_radius),
        "clearance": round(r.clearance),
        "shock_cord": r.shock_cord,
        "volume_mm3": (volume(r) * 100.0).round() / 100.0,
        "notes": r.notes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(p: Value) -> Request {
        request(&p).unwrap_or_else(|e| panic!("{p}: {e:?}"))
    }

    fn err(p: Value) -> &'static str {
        match request(&p) {
            Err(PlanError::Field { field, .. }) => field,
            Ok(_) => panic!("{p} should fail"),
        }
    }

    #[test]
    fn defaults_build_a_hollow_ogive_on_bt50() {
        let r = ok(json!({}));
        assert_eq!(r.shape_name, "ogive");
        assert!((r.nose.r * 2.0 - 24.7904).abs() < 1e-9);
        assert!((r.nose.shoulder_r * 2.0 - (24.13 - 0.3)).abs() < 1e-9);
        let s = steps(&r, 0.0);
        assert_eq!(s[0].command, SKETCH_CREATE);
        assert!(s.iter().any(|s| s.command == "sketch.spline.fit_point"));
        assert!(s.iter().any(|s| s.command == "solid.revolve" && s.creates));
        assert_eq!(s.last().unwrap().command, "solid.box");
        let v = reply(&r, BODY);
        assert_eq!(v["total_length"], json!(95.0));
        assert!(v["volume_mm3"].as_f64().unwrap() > 0.0);
    }

    #[test]
    fn every_shape_builds() {
        for name in SHAPES {
            for hollow in [true, false] {
                let r = ok(
                    json!({"shape": name, "hollow": hollow, "tube": "bt-60", "length": 120.0, "shoulder_length": 30.0}),
                );
                let s = steps(&r, 10.0);
                assert!(s.len() >= 6, "{name}");
                assert!(volume(&r) > 0.0);
            }
        }
        let r = ok(json!({"shape": "conical", "shock_cord": false}));
        assert!(
            !steps(&r, 0.0)
                .iter()
                .any(|s| s.command == "sketch.spline.fit_point")
        );
    }

    #[test]
    fn tip_rounding_shortens_the_nose() {
        let r = ok(json!({"shape": "conical", "tip_radius": 3.0}));
        let v = reply(&r, BODY);
        assert!(v["nose_length"].as_f64().unwrap() < 75.0);
        assert!(
            steps(&r, 0.0)
                .iter()
                .any(|s| s.command == "sketch.arc.three_point")
        );
        let r = ok(json!({"shape": "elliptical", "tip_radius": 1.0}));
        assert_eq!(r.tip_radius, 0.0);
        assert!(r.notes.iter().any(|n| n.contains("already rounder")));
    }

    #[test]
    fn solid_volume_without_cord_is_the_revolved_volume() {
        let r = ok(
            json!({"shape": "conical", "hollow": false, "shock_cord": false, "tube": "custom", "tube_od": 20.0, "tube_id": 19.0, "clearance": 0.0, "length": 60.0, "shoulder_length": 10.0}),
        );
        let expect = PI * 100.0 * 60.0 / 3.0 + PI * 9.5 * 9.5 * 10.0;
        assert!((volume(&r) - expect).abs() / expect < 1e-6);
    }

    #[test]
    fn band_area_values() {
        assert!((band_area(5.0, 20.0) - PI * 25.0).abs() < 1e-9);
        assert!((band_area(5.0, 0.0)).abs() < 1e-12);
        assert!((band_area(100.0, 2.0) - 400.0).abs() < 0.01);
        assert_eq!(band_area(-1.0, 2.0), 0.0);
    }

    #[test]
    fn bad_values() {
        assert_eq!(err(json!({"shoulder_length": 60.0})), "shoulder_length");
        assert_eq!(err(json!({"tube": "bt-20", "wall": 10.0})), "wall");
        assert_eq!(err(json!({"length": 10.0})), "length");
        assert_eq!(err(json!({"tip_radius": 7.0})), "tip_radius");
        assert_eq!(err(json!({"shape": "bullet"})), "shape");
        assert_eq!(err(json!({"length": "long"})), "length");
        assert_eq!(err(json!({"hollow": 1})), "hollow");
        assert_eq!(err(json!({"power_n": 0.1})), "power_n");
        assert_eq!(
            err(json!({"tube": "bt-5", "hollow": false, "wall": 4.0})),
            "shock_cord"
        );
        assert_eq!(err(json!([])), "params");
        assert_eq!(err(json!({"length": f64::MAX})), "length");
    }

    #[test]
    fn edge_values() {
        ok(json!({"length": 12.4, "shape": "ogive"}));
        ok(json!({"shoulder_length": 48.26}));
        ok(json!({"tube": "bt-5", "shoulder_length": 5.0, "wall": 0.8}));
        ok(json!({"tube": "bt-80", "length": 600.0, "shape": "lv-haack", "tip_radius": 5.0}));
    }
}
