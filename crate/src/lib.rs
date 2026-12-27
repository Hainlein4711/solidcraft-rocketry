#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

mod centering_ring;
mod common;
mod coupler;
mod fin_can;
mod host;
mod names;
mod nose_cone;
mod presets;
mod profile;

#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

    use craft::plugin::types::{FieldFailure, PluginError};
    use exports::craft::plugin::entry::Guest;
    use serde_json::{Value, json};

    use crate::centering_ring;
    use crate::common::{self, PlanError, Step};
    use crate::coupler;
    use crate::fin_can;
    use crate::host::commands;
    use crate::nose_cone;

    struct Plugin;

    impl Guest for Plugin {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
            commands::start();
            run_entry(&entry, &params).map_err(|e| commands::name_field(&entry, e))
        }
    }

    fn run_entry(entry: &str, params: &str) -> Result<String, PluginError> {
        let params: Value =
            serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
        let result = match entry {
            "nose-cone" => run_nose_cone(&params),
            "centering-ring" => run_centering_ring(&params),
            "fin-can" => run_fin_can(&params),
            "coupler" => run_coupler(&params),
            other => Err(invalid("entry", format!("unknown entry: {other}"))),
        };
        if result.is_ok() {
            let _ = commands::run("view.fit", "{}");
        }
        result
    }

    fn run_steps(steps: &[Step], fallbacks: &[&str]) -> Result<Vec<String>, PluginError> {
        let mut names: Vec<String> = fallbacks.iter().map(|s| (*s).to_string()).collect();
        let mut sketches: Vec<Value> = Vec::new();
        for step in steps {
            let mut call = step.params.clone();
            common::resolve_sketch_refs(&mut call, &sketches).map_err(from_plan)?;
            if !step.creates
                && let Some(target) = names.get(step.part)
            {
                call["targets"] = json!([target]);
            }
            let reply = commands::run(step.command, &call.to_string())?;
            if step.command == common::SKETCH_CREATE {
                let id = common::sketch_id(&parse(&reply)?)
                    .ok_or_else(|| invalid("reply", "sketch.create gave no sketch id"))?;
                sketches.push(id);
            }
            if step.creates
                && let Some(slot) = names.get_mut(step.part)
            {
                *slot = created(&reply, slot);
            }
        }
        Ok(names)
    }

    fn origin() -> Result<f64, PluginError> {
        let measure = parse(&commands::run("inspect.measure", "{}")?)?;
        Ok(common::origin_x(&measure))
    }

    fn run_nose_cone(params: &Value) -> Result<String, PluginError> {
        let r = nose_cone::request(params).map_err(from_plan)?;
        let names = run_steps(&nose_cone::steps(&r, origin()?), &[nose_cone::BODY])?;
        Ok(nose_cone::reply(&r, names.first().map(String::as_str).unwrap_or_default()).to_string())
    }

    fn run_centering_ring(params: &Value) -> Result<String, PluginError> {
        let r = centering_ring::request(params).map_err(from_plan)?;
        let names = run_steps(
            &centering_ring::steps(&r, origin()?),
            &centering_ring::BODIES,
        )?;
        let made: Vec<String> = names.into_iter().take(r.count as usize).collect();
        Ok(centering_ring::reply(&r, &made).to_string())
    }

    fn run_fin_can(params: &Value) -> Result<String, PluginError> {
        let r = fin_can::request(params).map_err(from_plan)?;
        let names = run_steps(&fin_can::steps(&r, origin()?), &[fin_can::BODY])?;
        Ok(fin_can::reply(&r, names.first().map(String::as_str).unwrap_or_default()).to_string())
    }

    fn run_coupler(params: &Value) -> Result<String, PluginError> {
        let r = coupler::request(params).map_err(from_plan)?;
        let names = run_steps(&coupler::steps(&r, origin()?), &[coupler::BODY])?;
        Ok(coupler::reply(&r, names.first().map(String::as_str).unwrap_or_default()).to_string())
    }

    fn created(reply: &str, fallback: &str) -> String {
        serde_json::from_str::<Value>(reply)
            .ok()
            .and_then(|v| {
                v.get("created_bodies")?
                    .get(0)?
                    .as_str()
                    .map(str::to_string)
            })
            .unwrap_or_else(|| fallback.to_string())
    }

    fn parse(text: &str) -> Result<Value, PluginError> {
        serde_json::from_str(text).map_err(|e| invalid("reply", e.to_string()))
    }

    fn from_plan(e: PlanError) -> PluginError {
        match e {
            PlanError::Field { field, reason } => invalid(field, reason),
        }
    }

    fn invalid(field: &str, reason: impl Into<String>) -> PluginError {
        PluginError::InvalidInput(FieldFailure {
            field: field.into(),
            reason: reason.into(),
        })
    }

    export!(Plugin);
}
