use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, boolean, choice, cylinder_step, extruded_profile,
    field, number, rectangle, round,
};

#[derive(Debug, Clone)]
pub struct StackAdapterRequest {
    pub outer_pitch: f64,
    pub inner_pitch: f64,
    pub thickness: f64,
    pub hole_diameter: f64,
    pub weight_cutout: bool,
}

pub fn request(params: &Value) -> Result<StackAdapterRequest, PlanError> {
    let preset = choice(
        params,
        "preset",
        "30.5-to-20",
        &["30.5-to-20", "30.5-to-25.5", "25.5-to-20", "custom"],
    )?;
    let (outer_pitch, inner_pitch) = match preset.as_str() {
        "30.5-to-20" => (30.5, 20.0),
        "30.5-to-25.5" => (30.5, 25.5),
        "25.5-to-20" => (25.5, 20.0),
        _ => (
            number(params, "outer_pitch", 30.5, (16.0, 45.0))?,
            number(params, "inner_pitch", 20.0, (10.0, 36.0))?,
        ),
    };
    let thickness = number(params, "thickness", 3.0, (2.0, 6.0))?;
    let hd_str = choice(params, "hole_diameter", "3.2", &["2.2", "3.2"])?;
    let hole_diameter = if hd_str == "2.2" { 2.2 } else { 3.2 };
    let weight_cutout = boolean(params, "weight_cutout", true)?;

    if outer_pitch <= inner_pitch + 4.0 {
        return Err(field(
            "inner_pitch",
            "outer_pitch must be at least 4 mm larger than inner_pitch",
        ));
    }

    Ok(StackAdapterRequest {
        outer_pitch,
        inner_pitch,
        thickness,
        hole_diameter,
        weight_cutout,
    })
}

pub fn steps(r: &StackAdapterRequest, origin_x: f64) -> Vec<Step> {
    let size = r.outer_pitch + 7.5;
    let cx = origin_x + size / 2.0;
    let cy = size / 2.0;
    let mut out = Vec::new();

    out.extend(extruded_profile(
        0,
        "XY",
        0.0,
        rectangle([origin_x, 0.0], [origin_x + size, size], 3.0),
        r.thickness,
        0,
        true,
        "FC Stack Adapter",
        "new",
    ));

    // Outer + inner mounting holes
    for pitch in [r.outer_pitch, r.inner_pitch] {
        let h = pitch / 2.0;
        for dx in [-h, h] {
            for dy in [-h, h] {
                out.push(cylinder_step(
                    0,
                    false,
                    "",
                    [cx + dx, cy + dy, -OVERRUN],
                    r.hole_diameter,
                    r.thickness + 2.0 * OVERRUN,
                    None,
                    "cut",
                ));
            }
        }
    }

    if r.weight_cutout {
        let cw = (r.inner_pitch - 6.0).max(6.0);
        out.push(block_step(
            0,
            false,
            "",
            &Block::centred(cx, cy, cw, cw, -OVERRUN, r.thickness + OVERRUN),
            "cut",
        ));
    }

    out
}

pub fn reply(r: &StackAdapterRequest, body: &str) -> Value {
    json!({
        "body": body,
        "outer_pitch_mm": round(r.outer_pitch),
        "inner_pitch_mm": round(r.inner_pitch),
        "thickness_mm": round(r.thickness)
    })
}
