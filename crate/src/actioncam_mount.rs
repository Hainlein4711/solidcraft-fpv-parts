use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, choice, cylinder_step, extruded_profile, number,
    polygon, round,
};

#[derive(Debug, Clone)]
pub struct ActionCamRequest {
    pub standoff_spacing: f64,
    pub standoff_diameter: f64,
    pub tilt_deg: f64,
    pub mount_style: String,
}

pub fn request(params: &Value) -> Result<ActionCamRequest, PlanError> {
    Ok(ActionCamRequest {
        standoff_spacing: number(params, "standoff_spacing", 28.0, (20.0, 36.0))?,
        standoff_diameter: number(params, "standoff_diameter", 5.0, (4.0, 6.0))?,
        tilt_deg: number(params, "tilt_deg", 25.0, (0.0, 45.0))?,
        mount_style: choice(
            params,
            "mount_style",
            "3-prong",
            &["3-prong", "flat-cradle"],
        )?,
    })
}

pub fn steps(r: &ActionCamRequest, origin_x: f64) -> Vec<Step> {
    let sleeve_od = r.standoff_diameter + 4.4;
    let base_w = r.standoff_spacing + sleeve_od + 2.0;
    let base_d = 18.0;
    let base_h = 10.0;
    let cx = origin_x + base_w / 2.0;
    let cy = base_d / 2.0;

    let mut out = Vec::new();
    // Standoff clamping base
    out.push(block_step(
        0,
        true,
        "Action-Cam Mount",
        &Block::new([origin_x, 0.0, 0.0], [origin_x + base_w, base_d, base_h]),
        "new",
    ));

    // Two vertical standoff sleeves
    for dx in [-r.standoff_spacing / 2.0, r.standoff_spacing / 2.0] {
        out.push(cylinder_step(
            0,
            false,
            "",
            [cx + dx, cy, -OVERRUN],
            r.standoff_diameter,
            base_h + 2.0 * OVERRUN,
            None,
            "cut",
        ));
    }

    // Tilted wedge platform on top
    let wedge_rise = base_d * r.tilt_deg.to_radians().sin();
    out.extend(extruded_profile(
        0,
        "YZ",
        cx - 10.0,
        polygon(&[
            [0.0, base_h - 0.5],
            [base_d, base_h - 0.5],
            [base_d, base_h + 3.0 + wedge_rise],
            [0.0, base_h + 3.0],
        ]),
        20.0,
        0,
        false,
        "",
        "join",
    ));

    if r.mount_style == "3-prong" {
        // 3 action-cam fingers (3 mm thick, 3 mm gaps -> total 15 mm) with M5 bolt bore
        let finger_h = 13.0;
        let fz0 = base_h + 2.5 + wedge_rise * 0.5;
        for dx in [-6.0, 0.0, 6.0] {
            out.push(block_step(
                0,
                false,
                "",
                &Block::centred(cx + dx, cy, 3.0, 12.0, fz0, fz0 + finger_h),
                "join",
            ));
        }
        out.push(cylinder_step(
            0,
            false,
            "",
            [cx - 9.0, cy, fz0 + finger_h - 5.5],
            5.2,
            18.0,
            Some([1.0, 0.0, 0.0]),
            "cut",
        ));
    }

    out
}

pub fn reply(r: &ActionCamRequest, body: &str) -> Value {
    json!({
        "body": body,
        "standoff_spacing_mm": round(r.standoff_spacing),
        "tilt_deg": round(r.tilt_deg),
        "mount_style": r.mount_style
    })
}
