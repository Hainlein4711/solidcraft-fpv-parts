#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

mod actioncam_mount;
mod antenna_gps_mount;
mod arm_bumper;
mod camera_cage;
#[allow(dead_code)]
mod common;
mod host;
#[cfg(test)]
mod probe;
mod stack_adapter;

#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

    use craft::plugin::types::{FieldFailure, PluginError};
    use exports::craft::plugin::entry::Guest;
    use serde_json::{Value, json};

    use crate::common::{self, PlanError, Step};
    use crate::host::commands;
    use crate::{
        actioncam_mount, antenna_gps_mount, arm_bumper, camera_cage, stack_adapter,
    };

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
        common::object(&params).map_err(from_plan)?;
        let result = match entry {
            "stack-adapter" => run_stack(&params),
            "actioncam-mount" => run_actioncam(&params),
            "antenna-gps-mount" => run_antenna(&params),
            "camera-cage" => run_cage(&params),
            "arm-bumper" => run_bumper(&params),
            other => Err(invalid("entry", format!("unknown entry: {other}"))),
        };
        if result.is_ok() {
            let _ = commands::run("view.fit", "{}");
        }
        result
    }

    fn run_steps(steps: &[Step], mut names: Vec<String>) -> Result<Vec<String>, PluginError> {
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

    fn first(names: &[String]) -> &str {
        names.first().map(String::as_str).unwrap_or_default()
    }

    fn run_stack(params: &Value) -> Result<String, PluginError> {
        let r = stack_adapter::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&stack_adapter::steps(&r, x), vec!["FC Stack Adapter".into()])?;
        Ok(stack_adapter::reply(&r, first(&names)).to_string())
    }

    fn run_actioncam(params: &Value) -> Result<String, PluginError> {
        let r = actioncam_mount::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&actioncam_mount::steps(&r, x), vec!["Action-Cam Mount".into()])?;
        Ok(actioncam_mount::reply(&r, first(&names)).to_string())
    }

    fn run_antenna(params: &Value) -> Result<String, PluginError> {
        let r = antenna_gps_mount::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&antenna_gps_mount::steps(&r, x), vec!["Antenna & GPS Mount".into()])?;
        Ok(antenna_gps_mount::reply(&r, first(&names)).to_string())
    }

    fn run_cage(params: &Value) -> Result<String, PluginError> {
        let r = camera_cage::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&camera_cage::steps(&r, x), vec!["FPV Camera Cage".into()])?;
        Ok(camera_cage::reply(&r, first(&names)).to_string())
    }

    fn run_bumper(params: &Value) -> Result<String, PluginError> {
        let r = arm_bumper::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&arm_bumper::steps(&r, x), vec!["Arm Bumper".into()])?;
        Ok(arm_bumper::reply(&r, first(&names)).to_string())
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::{
        actioncam_mount, antenna_gps_mount, arm_bumper, camera_cage, stack_adapter,
    };

    #[test]
    fn all_fpv_entries_plan_valid_steps() {
        let s = stack_adapter::request(&json!({})).unwrap();
        assert!(stack_adapter::steps(&s, 0.0).len() >= 10);

        let a = actioncam_mount::request(&json!({})).unwrap();
        assert!(actioncam_mount::steps(&a, 0.0).len() >= 8);

        let g = antenna_gps_mount::request(&json!({})).unwrap();
        assert!(antenna_gps_mount::steps(&g, 0.0).len() >= 6);

        let c = camera_cage::request(&json!({})).unwrap();
        assert_eq!(camera_cage::steps(&c, 0.0).len(), 4);

        let b = arm_bumper::request(&json!({})).unwrap();
        assert_eq!(arm_bumper::steps(&b, 0.0).len(), 7);
    }

    #[test]
    fn rejects_invalid_fpv_params() {
        assert!(
            stack_adapter::request(&json!({
                "preset": "custom",
                "outer_pitch": 22.0,
                "inner_pitch": 20.0
            }))
            .is_err()
        );
        assert!(
            camera_cage::request(&json!({
                "cam_width": "20",
                "frame_width": 22.0,
                "wall_thickness": 2.4
            }))
            .is_err()
        );
    }
}
