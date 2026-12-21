use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    Field { field: &'static str, reason: String },
}

pub fn field(field: &'static str, reason: impl Into<String>) -> PlanError {
    PlanError::Field {
        field,
        reason: reason.into(),
    }
}

pub fn round(v: f64) -> f64 {
    let r = (v * 1e9).round() / 1e9;
    if r == 0.0 { 0.0 } else { r }
}

pub fn number(
    params: &Value,
    key: &'static str,
    default: f64,
    range: (f64, f64),
) -> Result<f64, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => {
            let n = v.as_f64().ok_or_else(|| field(key, "must be a number"))?;
            if n.is_finite() && n >= range.0 && n <= range.1 {
                Ok(n)
            } else {
                Err(field(
                    key,
                    format!("must be between {} and {}", range.0, range.1),
                ))
            }
        }
    }
}

pub fn integer(
    params: &Value,
    key: &'static str,
    default: u32,
    range: (u32, u32),
) -> Result<u32, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => {
            let n = v
                .as_f64()
                .ok_or_else(|| field(key, "must be a whole number"))?;
            let whole = n.is_finite() && n.fract() == 0.0;
            if whole && n >= f64::from(range.0) && n <= f64::from(range.1) {
                // In range, so the conversion is exact.
                Ok(n as u32)
            } else {
                Err(field(
                    key,
                    format!("must be a whole number from {} to {}", range.0, range.1),
                ))
            }
        }
    }
}

pub fn boolean(params: &Value, key: &'static str, default: bool) -> Result<bool, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => v
            .as_bool()
            .ok_or_else(|| field(key, "must be true or false")),
    }
}

pub fn choice(
    params: &Value,
    key: &'static str,
    default: &str,
    allowed: &[&str],
) -> Result<String, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default.to_string()),
        Some(v) => {
            let s = v.as_str().ok_or_else(|| field(key, "must be a string"))?;
            if allowed.contains(&s) {
                Ok(s.to_string())
            } else {
                Err(field(
                    key,
                    format!("must be one of: {}", allowed.join(", ")),
                ))
            }
        }
    }
}

pub fn max_x(measure: &Value) -> Option<f64> {
    measure
        .get("bodies")?
        .as_array()?
        .iter()
        .filter_map(|b| b.get("bbox")?.get("max")?.get(0)?.as_f64())
        .reduce(f64::max)
}

pub fn origin_x(measure: &Value) -> f64 {
    round(max_x(measure).map(|x| x + 10.0).unwrap_or(0.0))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub command: &'static str,
    pub params: Value,
    pub part: usize,
    pub creates: bool,
}

pub fn box_step(
    part: usize,
    creates: bool,
    body_name: Option<&str>,
    corner: [f64; 3],
    size: [f64; 3],
    op: Option<&str>,
) -> Step {
    let mut params = json!({
        "length": round(size[0]),
        "width": round(size[1]),
        "height": round(size[2]),
        "corner": corner.map(round),
    });
    if let Some(name) = body_name.filter(|_| creates) {
        params["body_name"] = json!(name);
    }
    if let Some(op) = op {
        params["operation"] = json!(op);
    }
    Step {
        command: "solid.box",
        params,
        part,
        creates,
    }
}

pub fn cylinder_step(
    part: usize,
    creates: bool,
    body_name: Option<&str>,
    base: [f64; 3],
    diameter: f64,
    height: f64,
    op: Option<&str>,
) -> Step {
    let mut params = json!({
        "base": base.map(round),
        "diameter": round(diameter),
        "height": round(height),
    });
    if let Some(name) = body_name.filter(|_| creates) {
        params["body_name"] = json!(name);
    }
    if let Some(op) = op {
        params["operation"] = json!(op);
    }
    Step {
        command: "solid.cylinder",
        params,
        part,
        creates,
    }
}

pub fn cone_step(
    part: usize,
    base: [f64; 3],
    diameter: f64,
    top_diameter: f64,
    height: f64,
    op: &str,
) -> Step {
    cone_axis_step(part, base, diameter, top_diameter, height, None, op)
}

pub fn cone_axis_step(
    part: usize,
    base: [f64; 3],
    diameter: f64,
    top_diameter: f64,
    height: f64,
    axis: Option<[f64; 3]>,
    op: &str,
) -> Step {
    let mut params = json!({
        "base": base.map(round),
        "diameter": round(diameter),
        "top_diameter": round(top_diameter),
        "height": round(height),
        "operation": op,
    });
    if let Some(ax) = axis {
        params["axis"] = json!(ax.map(round));
    }
    Step {
        command: "solid.cone",
        params,
        part,
        creates: false,
    }
}

/// `part` of a step that acts on no body (a sketch command): the runner adds no `targets`.
pub const NO_BODY: usize = usize::MAX;

/// The command whose reply gives the id later steps refer to with [`sketch_ref`].
pub const SKETCH_CREATE: &str = "sketch.create";

const SKETCH_REF: &str = "$sketch";

/// A placeholder for the id of the `index`-th sketch this entry creates (counted from 0).
pub fn sketch_ref(index: usize) -> Value {
    json!({ SKETCH_REF: index })
}

/// The sketch id in a `sketch.create` reply.
pub fn sketch_id(reply: &Value) -> Option<Value> {
    match reply.get("sketch")? {
        id @ (Value::Number(_) | Value::String(_)) => Some(id.clone()),
        _ => None,
    }
}

/// Replaces every [`sketch_ref`] placeholder in `params` with the id of that sketch.
pub fn resolve_sketch_refs(params: &mut Value, sketches: &[Value]) -> Result<(), PlanError> {
    let wanted = params
        .as_object()
        .filter(|o| o.len() == 1)
        .and_then(|o| o.get(SKETCH_REF))
        .map(|v| v.as_u64().and_then(|i| usize::try_from(i).ok()));
    match wanted {
        Some(index) => {
            let id = index
                .and_then(|i| sketches.get(i))
                .ok_or_else(|| field("sketch", "refers to a sketch this entry has not made"))?;
            *params = id.clone();
            Ok(())
        }
        None => match params {
            Value::Array(items) => items
                .iter_mut()
                .try_for_each(|v| resolve_sketch_refs(v, sketches)),
            Value::Object(map) => map
                .values_mut()
                .try_for_each(|v| resolve_sketch_refs(v, sketches)),
            _ => Ok(()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sketch_refs_are_replaced_with_created_ids() {
        let mut params = json!({
            "sections": [{"sketch": sketch_ref(0)}, {"sketch": sketch_ref(1)}],
            "distance": 5.0,
        });
        resolve_sketch_refs(&mut params, &[json!(4), json!(7)]).unwrap();
        assert_eq!(
            params,
            json!({"sections": [{"sketch": 4}, {"sketch": 7}], "distance": 5.0})
        );
    }

    #[test]
    fn a_ref_to_a_sketch_not_yet_made_is_an_error() {
        let mut params = json!({"sketch": sketch_ref(2)});
        let err = resolve_sketch_refs(&mut params, &[json!(1)]).unwrap_err();
        assert!(matches!(
            err,
            PlanError::Field {
                field: "sketch",
                ..
            }
        ));
    }

    #[test]
    fn params_without_refs_are_unchanged() {
        let before = json!({"diameter": 35.0, "base": [1.0, 2.0, 0.0], "body_name": "x"});
        let mut params = before.clone();
        resolve_sketch_refs(&mut params, &[]).unwrap();
        assert_eq!(params, before);
    }

    #[test]
    fn sketch_id_is_read_from_the_reply() {
        assert_eq!(
            sketch_id(&json!({"sketch": 3, "name": "Sketch2"})),
            Some(json!(3))
        );
        assert_eq!(
            sketch_id(&json!({"sketch": "Sketch2"})),
            Some(json!("Sketch2"))
        );
        assert_eq!(sketch_id(&json!({"name": "Sketch2"})), None);
        assert_eq!(sketch_id(&json!({"sketch": null})), None);
        assert_eq!(sketch_id(&json!([1, 2])), None);
    }
}
