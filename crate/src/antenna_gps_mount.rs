use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, boolean, choice, cylinder_step, number, round,
};

#[derive(Debug, Clone)]
pub struct AntennaGpsRequest {
    pub standoff_spacing: f64,
    pub standoff_diameter: f64,
    pub sma_hole: bool,
    pub t_antenna_slot: bool,
    pub gps_bay: String,
    pub tilt_deg: f64,
}

pub fn request(params: &Value) -> Result<AntennaGpsRequest, PlanError> {
    Ok(AntennaGpsRequest {
        standoff_spacing: number(params, "standoff_spacing", 26.0, (18.0, 36.0))?,
        standoff_diameter: number(params, "standoff_diameter", 5.0, (4.0, 6.0))?,
        sma_hole: boolean(params, "sma_hole", true)?,
        t_antenna_slot: boolean(params, "t_antenna_slot", true)?,
        gps_bay: choice(
            params,
            "gps_bay",
            "m10-18mm",
            &["none", "m10-18mm", "m8-25mm"],
        )?,
        tilt_deg: number(params, "tilt_deg", 20.0, (0.0, 45.0))?,
    })
}

pub fn steps(r: &AntennaGpsRequest, origin_x: f64) -> Vec<Step> {
    let pod_w = r.standoff_spacing + r.standoff_diameter + 8.0;
    let pod_d = 22.0;
    let pod_h = 12.0;
    let cx = origin_x + pod_w / 2.0;
    let cy = pod_d / 2.0;

    let mut out = Vec::new();
    out.push(block_step(
        0,
        true,
        "Antenna & GPS Mount",
        &Block::new([origin_x, 0.0, 0.0], [origin_x + pod_w, pod_d, pod_h]),
        "new",
    ));

    // Standoff bores
    for dx in [-r.standoff_spacing / 2.0, r.standoff_spacing / 2.0] {
        out.push(cylinder_step(
            0,
            false,
            "",
            [cx + dx, 6.0, -OVERRUN],
            r.standoff_diameter,
            pod_h + 2.0 * OVERRUN,
            None,
            "cut",
        ));
    }

    if r.sma_hole {
        out.push(cylinder_step(
            0,
            false,
            "",
            [cx - 6.0, pod_d - 4.0, pod_h / 2.0],
            6.5,
            10.0,
            Some([0.0, 1.0, 0.0]),
            "cut",
        ));
    }

    if r.t_antenna_slot {
        out.push(cylinder_step(
            0,
            false,
            "",
            [cx + 6.0, pod_d - 4.0, pod_h / 2.0],
            4.5,
            10.0,
            Some([0.0, 1.0, 0.0]),
            "cut",
        ));
    }

    if r.gps_bay != "none" {
        let gps_size = if r.gps_bay == "m10-18mm" { 18.4 } else { 25.4 };
        let wall = 2.0;
        let tray_w = gps_size + 2.0 * wall;
        let tray_h = 8.0;
        out.push(block_step(
            0,
            false,
            "",
            &Block::centred(cx, cy + 4.0, tray_w, tray_w, pod_h, pod_h + tray_h),
            "join",
        ));
        out.push(block_step(
            0,
            false,
            "",
            &Block::centred(
                cx,
                cy + 4.0,
                gps_size,
                gps_size,
                pod_h + 2.0,
                pod_h + tray_h + OVERRUN,
            ),
            "cut",
        ));
    }

    out
}

pub fn reply(r: &AntennaGpsRequest, body: &str) -> Value {
    json!({
        "body": body,
        "standoff_spacing_mm": round(r.standoff_spacing),
        "gps_bay": r.gps_bay,
        "tilt_deg": round(r.tilt_deg)
    })
}
