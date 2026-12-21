use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, choice, cylinder_step, number, round,
};

#[derive(Debug, Clone)]
pub struct ArmBumperRequest {
    pub arm_width: f64,
    pub arm_thickness: f64,
    pub motor_pattern: String,
    pub bumper_length: f64,
}

pub fn request(params: &Value) -> Result<ArmBumperRequest, PlanError> {
    Ok(ArmBumperRequest {
        arm_width: number(params, "arm_width", 12.0, (8.0, 20.0))?,
        arm_thickness: number(params, "arm_thickness", 5.0, (3.0, 7.0))?,
        motor_pattern: choice(params, "motor_pattern", "16x16", &["16x16", "19x19"])?,
        bumper_length: number(params, "bumper_length", 10.0, (6.0, 18.0))?,
    })
}

pub fn steps(r: &ArmBumperRequest, origin_x: f64) -> Vec<Step> {
    let motor_d: f64 = if r.motor_pattern == "19x19" { 28.0 } else { 24.0 };
    let hole_r = if r.motor_pattern == "19x19" { 9.5 } else { 8.0 };
    let wall = 2.4;
    let total_w = motor_d.max(r.arm_width + 2.0 * wall);
    let total_l = motor_d + r.bumper_length;
    let total_h = r.arm_thickness + 4.5;
    let cx = origin_x + total_w / 2.0;
    let motor_cy = motor_d / 2.0 + r.bumper_length;

    let mut out = Vec::new();
    // Main bumper body
    out.push(block_step(
        0,
        true,
        "Arm Bumper",
        &Block::new([origin_x, 0.0, 0.0], [origin_x + total_w, total_l, total_h]),
        "new",
    ));

    // Carbon arm pocket entering from +Y
    out.push(block_step(
        0,
        false,
        "",
        &Block::new(
            [
                cx - r.arm_width / 2.0,
                r.bumper_length,
                2.5,
            ],
            [
                cx + r.arm_width / 2.0,
                total_l + OVERRUN,
                2.5 + r.arm_thickness + 0.3,
            ],
        ),
        "cut",
    ));

    // Center motor shaft cutout
    out.push(cylinder_step(
        0,
        false,
        "",
        [cx, motor_cy, -OVERRUN],
        8.0,
        total_h + 2.0 * OVERRUN,
        None,
        "cut",
    ));

    // 4x M3 motor mounting holes
    for i in 0..4 {
        let angle = (f64::from(i) * 90.0 + 45.0).to_radians();
        let hx = cx + hole_r * angle.cos();
        let hy = motor_cy + hole_r * angle.sin();
        out.push(cylinder_step(
            0,
            false,
            "",
            [hx, hy, -OVERRUN],
            3.2,
            total_h + 2.0 * OVERRUN,
            None,
            "cut",
        ));
    }

    out
}

pub fn reply(r: &ArmBumperRequest, body: &str) -> Value {
    json!({
        "body": body,
        "motor_pattern": r.motor_pattern,
        "bumper_length_mm": round(r.bumper_length)
    })
}
