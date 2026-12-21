use std::f64::consts::PI;

use serde_json::{Value, json};

use crate::common::{PlanError, Step, boolean, cone_step, cylinder_step, field, number, round};
use crate::presets::{self, Tube};

pub const BODY: &str = "Tube coupler";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub tube: Tube,
    pub od: f64,
    pub id: f64,
    pub length: f64,
    /// Width of the centre stop band, `None` without one.
    pub band: Option<f64>,
}

impl Request {
    /// Height of the 45° chamfer under the band.
    fn chamfer(&self) -> f64 {
        (self.tube.od - self.od) / 2.0
    }
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let tube = presets::tube(params, "bt-50")?;
    let clearance = number(params, "clearance", 0.3, (0.0, 2.0))?;
    let length = number(params, "length", 0.0, (0.0, 400.0))?;
    let wall = number(params, "wall", 1.6, (0.8, 10.0))?;
    let band = boolean(params, "stop_band", true)?;
    let band_width = number(params, "band_width", 5.0, (1.0, 50.0))?;
    let od = tube.id - clearance;
    let id = od - 2.0 * wall;
    if id < 3.0 {
        return Err(field(
            "wall",
            format!(
                "is too thick: it leaves a bore under 3 mm in a {:.2} mm coupler",
                od
            ),
        ));
    }
    let length = if length == 0.0 {
        (2.0 * tube.id).round()
    } else {
        length
    };
    if length < 10.0 {
        return Err(field("length", "must be 0 (auto) or at least 10 mm"));
    }
    let r = Request {
        tube,
        od,
        id,
        length,
        band: band.then_some(band_width),
    };
    if let Some(w) = r.band
        && (r.length - w - 2.0 * r.chamfer()) / 2.0 < 5.0
    {
        return Err(field(
            "band_width",
            "leaves less than 5 mm of coupler on each side of the stop band",
        ));
    }
    Ok(r)
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let reach = r.tube.od / 2.0;
    let cx = round(origin_x + reach);
    let cy = round(reach);
    let mut out = vec![cylinder_step(
        0,
        true,
        Some(BODY),
        [cx, cy, 0.0],
        r.od,
        r.length,
        None,
    )];
    if let Some(w) = r.band {
        let c = r.chamfer();
        let bottom = (r.length - w) / 2.0;
        out.push(cone_step(
            0,
            [cx, cy, bottom - c],
            r.od,
            r.tube.od,
            c,
            "join",
        ));
        out.push(cylinder_step(
            0,
            false,
            None,
            [cx, cy, bottom],
            r.tube.od,
            w,
            Some("join"),
        ));
    }
    out.push(cylinder_step(
        0,
        false,
        None,
        [cx, cy, -1.0],
        r.id,
        r.length + 2.0,
        Some("cut"),
    ));
    out
}

pub fn volume(r: &Request) -> f64 {
    let (ro, ri) = (r.od / 2.0, r.id / 2.0);
    let mut v = PI * (ro * ro - ri * ri) * r.length;
    if let Some(w) = r.band {
        let rt = r.tube.od / 2.0;
        let c = r.chamfer();
        v += PI * (rt * rt - ro * ro) * w;
        v += PI * c / 3.0 * (ro * ro + ro * rt + rt * rt) - PI * ro * ro * c;
    }
    v
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "outer_diameter": round(r.od),
        "inner_diameter": round(r.id),
        "length": round(r.length),
        "stop_band": r.band.is_some(),
        "band_diameter": r.band.map(|_| round(r.tube.od)),
        "volume_mm3": (volume(r) * 100.0).round() / 100.0,
        "notes": ["Print it standing upright; the stop band's underside is a 45° chamfer. Check the fit in your own tubes."],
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
    fn defaults() {
        let r = request(&json!({})).unwrap();
        assert!((r.od - 23.83).abs() < 1e-9);
        assert!((r.id - 20.63).abs() < 1e-9);
        assert_eq!(r.length, 48.0);
        assert_eq!(steps(&r, 0.0).len(), 4);
        let no_band = request(&json!({"stop_band": false, "length": 50.0})).unwrap();
        assert_eq!(steps(&no_band, 0.0).len(), 2);
        let v = volume(&no_band);
        assert!((v - PI * (11.915f64.powi(2) - 10.315f64.powi(2)) * 50.0).abs() < 1e-6);
        assert!(volume(&request(&json!({"length": 50.0})).unwrap()) > v);
    }

    #[test]
    fn bad_values() {
        assert_eq!(err(json!({"tube": "bt-20", "wall": 10.0})), "wall");
        assert_eq!(err(json!({"length": 5.0})), "length");
        assert_eq!(
            err(json!({"length": 20.0, "band_width": 15.0})),
            "band_width"
        );
        assert_eq!(err(json!({"stop_band": "yes"})), "stop_band");
        assert_eq!(err(json!(3)), "params");
    }
}
