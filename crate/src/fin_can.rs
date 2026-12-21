use std::f64::consts::PI;

use serde_json::{Value, json};

use crate::common::{
    NO_BODY, PlanError, SKETCH_CREATE, Step, boolean, choice, cylinder_step, field, number, round,
    sketch_ref,
};
use crate::presets::{self, Tube};

pub const BODY: &str = "Fin can";

pub const FIN_COUNTS: &[&str] = &["3", "4", "6"];

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub tube: Tube,
    pub sleeve_id: f64,
    pub wall: f64,
    pub sleeve_length: f64,
    pub fins: u32,
    pub root_chord: f64,
    pub tip_chord: f64,
    pub span: f64,
    pub sweep: f64,
    pub thickness: f64,
    /// Width of the root reinforcement on each side, 0 for none.
    pub reinforcement: f64,
}

impl Request {
    fn ri(&self) -> f64 {
        self.sleeve_id / 2.0
    }
    fn ro(&self) -> f64 {
        self.ri() + self.wall
    }
    /// Where the fins start inside the sleeve's wall.
    fn embed(&self) -> f64 {
        self.ri() + self.wall / 2.0
    }
    /// Height of the tip's trailing edge above the aft end.
    pub fn tip_trailing(&self) -> f64 {
        self.root_chord - self.sweep - self.tip_chord
    }
    /// The trailing edge is flat on the bed, or rises at 45° or steeper.
    pub fn support_free(&self) -> bool {
        let z = self.tip_trailing();
        z <= 1e-9 || z >= self.span - 1e-9
    }
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let tube = presets::tube(params, "bt-50")?;
    let clearance = number(params, "clearance", 0.3, (0.0, 2.0))?;
    let wall = number(params, "wall", 1.6, (0.8, 6.0))?;
    let sleeve_length = number(params, "sleeve_length", 60.0, (10.0, 400.0))?;
    let fins = choice(params, "fins", "4", FIN_COUNTS)?;
    let root_chord = number(params, "root_chord", 50.0, (5.0, 400.0))?;
    let tip_chord = number(params, "tip_chord", 25.0, (0.0, 400.0))?;
    let span = number(params, "span", 35.0, (5.0, 300.0))?;
    let sweep = number(params, "sweep", 25.0, (0.0, 400.0))?;
    let thickness = number(params, "thickness", 3.0, (1.0, 10.0))?;
    let reinforce = boolean(params, "root_reinforcement", true)?;
    let reinforcement = number(params, "reinforcement_size", 2.5, (0.5, 10.0))?;
    let fins = match fins.as_str() {
        "3" => 3,
        "6" => 6,
        _ => 4,
    };
    let r = Request {
        tube,
        sleeve_id: tube.od + clearance,
        wall,
        sleeve_length,
        fins,
        root_chord,
        tip_chord,
        span,
        sweep,
        thickness,
        reinforcement: if reinforce { reinforcement } else { 0.0 },
    };
    if root_chord > sleeve_length {
        return Err(field(
            "root_chord",
            format!("must not be longer than the sleeve ({sleeve_length} mm)"),
        ));
    }
    if r.tip_trailing() < -1e-9 {
        return Err(field(
            "sweep",
            "puts the fin tip's trailing edge aft of the can's aft end: make sweep + tip chord at most the root chord",
        ));
    }
    let half = thickness / 2.0 + r.reinforcement;
    // Two neighbouring fins of half-width `half` overlap within this radius of the axis.
    let overlap = half / (PI / f64::from(fins)).sin();
    if overlap >= r.embed() {
        return Err(field(
            "thickness",
            format!(
                "the fins intersect each other at the root: use fewer or thinner fins, or less reinforcement (fins and reinforcement reach {:.1} mm from the axis, the sleeve wall starts at {:.1} mm)",
                overlap,
                r.embed()
            ),
        ));
    }
    if half >= r.ro() {
        return Err(field(
            "reinforcement_size",
            "the root reinforcement is too wide for this sleeve",
        ));
    }
    Ok(r)
}

fn rot(cx: f64, cy: f64, a: f64, u: f64, v: f64) -> [f64; 2] {
    let (s, c) = a.sin_cos();
    [round(cx + u * c - v * s), round(cy + u * s + v * c)]
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let reach = r.ro() + r.span;
    let cx = round(origin_x + reach);
    let cy = round(reach);
    let mut out = vec![
        cylinder_step(
            0,
            true,
            Some(BODY),
            [cx, cy, 0.0],
            2.0 * r.ro(),
            r.sleeve_length,
            None,
        ),
        cylinder_step(
            0,
            false,
            None,
            [cx, cy, -1.0],
            r.sleeve_id,
            r.sleeve_length + 2.0,
            Some("cut"),
        ),
    ];
    let (e, ro, s) = (r.embed(), r.ro(), r.span);
    let z_tte = r.tip_trailing();
    let z_tle = r.root_chord - r.sweep;
    let mut outline = vec![
        [e, 0.0],
        [ro, 0.0],
        [ro + s, z_tte],
        [ro + s, z_tle],
        [ro, r.root_chord],
        [e, r.root_chord],
    ];
    if r.tip_chord <= 1e-9 {
        outline.remove(3);
    }
    let outline: Vec<[f64; 2]> = outline.into_iter().map(|p| p.map(round)).collect();
    let mut sketches = 0;
    for k in 0..r.fins {
        let a = 2.0 * PI * f64::from(k) / f64::from(r.fins);
        let (sa, ca) = a.sin_cos();
        out.push(Step {
            command: SKETCH_CREATE,
            params: json!({
                "name": format!("Fin {}", k + 1),
                "plane": {"origin": [cx, cy, 0.0], "x_dir": [round(ca), round(sa), 0.0], "y_dir": [0.0, 0.0, 1.0]},
            }),
            part: NO_BODY,
            creates: false,
        });
        out.push(Step {
            command: "sketch.line",
            params: json!({"sketch": sketch_ref(sketches), "points": outline, "closed": true}),
            part: NO_BODY,
            creates: false,
        });
        out.push(Step {
            command: "sketch.finish",
            params: json!({}),
            part: NO_BODY,
            creates: false,
        });
        out.push(Step {
            command: "solid.extrude",
            params: json!({
                "sketch": sketch_ref(sketches),
                "direction": "symmetric",
                "distance": round(r.thickness),
                "operation": "join",
                "name": format!("Fin {}", k + 1),
            }),
            part: 0,
            creates: false,
        });
        sketches += 1;
    }
    if r.reinforcement > 0.0 {
        let half = r.thickness / 2.0;
        let wide = half + r.reinforcement;
        let rc = (ro * ro - wide * wide).max(0.0).sqrt().max(e + 0.05);
        out.push(Step {
            command: SKETCH_CREATE,
            params: json!({
                "name": "Fin root reinforcement",
                "plane": {"origin": [0.0, 0.0, 0.0], "x_dir": [1.0, 0.0, 0.0], "y_dir": [0.0, 1.0, 0.0]},
            }),
            part: NO_BODY,
            creates: false,
        });
        for k in 0..r.fins {
            let a = 2.0 * PI * f64::from(k) / f64::from(r.fins);
            let pts = [
                (e, -wide),
                (rc, -wide),
                (ro + r.reinforcement, -half),
                (ro + r.reinforcement, half),
                (rc, wide),
                (e, wide),
            ];
            let pts: Vec<[f64; 2]> = pts.iter().map(|(u, v)| rot(cx, cy, a, *u, *v)).collect();
            out.push(Step {
                command: "sketch.line",
                params: json!({"sketch": sketch_ref(sketches), "points": pts, "closed": true}),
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
            command: "solid.extrude",
            params: json!({
                "sketch": sketch_ref(sketches),
                "distance": round(r.root_chord),
                "operation": "join",
                "name": "Fin root reinforcement",
            }),
            part: 0,
            creates: false,
        });
    }
    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    let mut notes = vec![
        "Print it standing on its aft end (the end where the fins' trailing edges are)."
            .to_string(),
        "Check the sleeve's fit on your own tube; change the clearance if it is tight or loose."
            .to_string(),
    ];
    if !r.support_free() {
        notes.push(format!(
            "The fins' trailing edges rise at less than 45° ({:.1} mm over a {:.1} mm span) and need supports: make sweep + tip chord equal the root chord, or let them rise by at least the span.",
            r.tip_trailing(),
            r.span
        ));
    }
    json!({
        "body": body,
        "fins": r.fins,
        "sleeve_inner_diameter": round(r.sleeve_id),
        "sleeve_outer_diameter": round(2.0 * r.ro()),
        "sleeve_length": round(r.sleeve_length),
        "span_diameter": round(2.0 * (r.ro() + r.span)),
        "root_chord": round(r.root_chord),
        "tip_chord": round(r.tip_chord),
        "span": round(r.span),
        "sweep": round(r.sweep),
        "fin_area_mm2": round((r.root_chord + r.tip_chord) / 2.0 * r.span),
        "tip_trailing_edge_height": round(r.tip_trailing()),
        "support_free": r.support_free(),
        "notes": notes,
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
    fn defaults_are_support_free() {
        let r = request(&json!({})).unwrap();
        assert_eq!(r.fins, 4);
        assert_eq!(r.tip_trailing(), 0.0);
        assert!(r.support_free());
        let s = steps(&r, 0.0);
        // sleeve + bore, 4 per fin, reinforcement sketch + 4 outlines + finish + extrude.
        assert_eq!(s.len(), 2 + 4 * 4 + 1 + 4 + 2);
        assert_eq!(s.iter().filter(|s| s.creates).count(), 1);
        let v = reply(&r, BODY);
        assert_eq!(v["fin_area_mm2"], json!(1312.5));
        assert!((v["sleeve_inner_diameter"].as_f64().unwrap() - 25.0904).abs() < 1e-9);
    }

    #[test]
    fn fin_counts_and_planforms() {
        for n in ["3", "4", "6"] {
            let r = request(&json!({"fins": n, "tube": "bt-60"})).unwrap();
            assert_eq!(
                steps(&r, 0.0)
                    .iter()
                    .filter(|s| s.command == "solid.extrude")
                    .count(),
                r.fins as usize + 1
            );
        }
        let r = request(&json!({"tip_chord": 0.0, "sweep": 50.0, "root_reinforcement": false}))
            .unwrap();
        let s = steps(&r, 0.0);
        assert_eq!(s[3].params["points"].as_array().unwrap().len(), 5);
        let r = request(&json!({"sweep": 10.0})).unwrap();
        assert!(!r.support_free());
        assert!(reply(&r, BODY)["notes"].as_array().unwrap().len() == 3);
        let r = request(&json!({"sweep": 0.0, "tip_chord": 15.0, "span": 35.0})).unwrap();
        assert!(r.support_free());
    }

    #[test]
    fn bad_values() {
        assert_eq!(
            err(json!({"tube": "bt-5", "fins": "6", "thickness": 4.0, "reinforcement_size": 4.0})),
            "thickness"
        );
        assert_eq!(err(json!({"sweep": 40.0})), "sweep");
        assert_eq!(err(json!({"root_chord": 80.0})), "root_chord");
        assert_eq!(err(json!({"fins": "5"})), "fins");
        assert_eq!(err(json!({"fins": 4})), "fins");
        assert_eq!(err(json!({"span": -1.0})), "span");
        assert_eq!(err(json!(null)), "params");
    }
}
