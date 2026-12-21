use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, choice, cylinder_step, field, number, round,
};

#[derive(Debug, Clone)]
pub struct CameraCageRequest {
    pub cam_width: f64,
    pub frame_width: f64,
    pub wall_thickness: f64,
}

pub fn request(params: &Value) -> Result<CameraCageRequest, PlanError> {
    let cw_str = choice(params, "cam_width", "19", &["14", "19", "20"])?;
    let cam_width = match cw_str.as_str() {
        "14" => 14.2,
        "20" => 20.2,
        _ => 19.2,
    };
    let frame_width = number(params, "frame_width", 28.0, (22.0, 34.0))?;
    let wall_thickness = number(params, "wall_thickness", 2.4, (2.0, 4.0))?;
    if frame_width < cam_width + 2.0 * wall_thickness {
        return Err(field(
            "frame_width",
            "frame_width too narrow for camera width + side walls",
        ));
    }
    Ok(CameraCageRequest {
        cam_width,
        frame_width,
        wall_thickness,
    })
}

pub fn steps(r: &CameraCageRequest, origin_x: f64) -> Vec<Step> {
    let depth = 22.0;
    let height = 22.0;
    let cx = origin_x + r.frame_width / 2.0;
    let cy = depth / 2.0;
    let base_t = 3.0;

    let mut out = Vec::new();
    // Base plate + side brackets
    out.push(block_step(
        0,
        true,
        "FPV Camera Cage",
        &Block::new([origin_x, 0.0, 0.0], [origin_x + r.frame_width, depth, base_t]),
        "new",
    ));

    let side_w = (r.frame_width - r.cam_width) / 2.0;
    out.push(block_step(
        0,
        false,
        "",
        &Block::new([origin_x, 0.0, base_t], [origin_x + side_w, depth, height]),
        "join",
    ));
    out.push(block_step(
        0,
        false,
        "",
        &Block::new(
            [origin_x + r.frame_width - side_w, 0.0, base_t],
            [origin_x + r.frame_width, depth, height],
        ),
        "join",
    ));

    // M2 camera pivot holes through both side walls
    out.push(cylinder_step(
        0,
        false,
        "",
        [origin_x - OVERRUN, cy, height * 0.58],
        2.2,
        r.frame_width + 2.0 * OVERRUN,
        Some([1.0, 0.0, 0.0]),
        "cut",
    ));
    let _ = cx;

    out
}

pub fn reply(r: &CameraCageRequest, body: &str) -> Value {
    json!({
        "body": body,
        "cam_width_mm": round(r.cam_width),
        "frame_width_mm": round(r.frame_width),
        "wall_thickness_mm": round(r.wall_thickness)
    })
}
