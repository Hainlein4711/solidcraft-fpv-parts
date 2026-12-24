use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, boolean, choice, cylinder_step, extruded_profile, number,
    polygon, round,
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

    // Both antenna bores start in the rear face and open into a chamber that is open below: room for
    // the SMA nut, and the way out for the cables, clear of the standoffs.
    let chamber_y0 = 9.8;
    let bore = |out: &mut Vec<Step>, x: f64, d: f64, chamber_w: f64, chamber_y1: f64, top: f64| {
        out.push(cylinder_step(
            0,
            false,
            "",
            [x, chamber_y1 - OVERRUN, pod_h / 2.0],
            d,
            pod_d - chamber_y1 + 2.0 * OVERRUN,
            Some([0.0, 1.0, 0.0]),
            "cut",
        ));
        out.push(block_step(
            0,
            false,
            "",
            &Block::new(
                [x - chamber_w / 2.0, chamber_y0, -OVERRUN],
                [x + chamber_w / 2.0, chamber_y1, top],
            ),
            "cut",
        ));
    };
    if r.sma_hole {
        bore(&mut out, cx - 6.0, 6.5, 9.6, pod_d - 3.2, pod_h - 1.2);
    }
    if r.t_antenna_slot {
        bore(&mut out, cx + 6.0, 4.5, 5.5, pod_d - 7.0, pod_h / 2.0 + 2.6);
    }

    if r.gps_bay != "none" {
        let gps_size = if r.gps_bay == "m10-18mm" { 18.4 } else { 25.4 };
        let wall = 2.0;
        let tray_w = gps_size + 2.0 * wall;
        let tray_h = 8.0;
        // The tray leans back about its lower rear edge, front edge up, on a solid wedge.
        let (st, ct) = r.tilt_deg.to_radians().sin_cos();
        let rear = cy + 4.0 + tray_w * ct / 2.0;
        // f along the bay floor to the front, u out of it.
        let at = |f: f64, u: f64| [rear - f * ct + u * st, pod_h + f * st + u * ct];
        let mut wedge = vec![at(0.0, 0.0), at(0.0, tray_h), at(tray_w, tray_h), at(tray_w, 0.0)];
        if r.tilt_deg > 0.5 {
            wedge.push([rear - tray_w * ct, pod_h]);
        }
        out.extend(extruded_profile(
            0,
            "YZ",
            cx - tray_w / 2.0,
            polygon(&wedge),
            tray_w,
            0,
            false,
            "",
            "join",
        ));
        out.extend(extruded_profile(
            1,
            "YZ",
            cx - gps_size / 2.0,
            polygon(&[
                at(wall, 2.0),
                at(wall, tray_h + OVERRUN),
                at(wall + gps_size, tray_h + OVERRUN),
                at(wall + gps_size, 2.0),
            ]),
            gps_size,
            0,
            false,
            "",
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

#[cfg(test)]
mod function_tests {
    use super::*;
    use crate::probe::{Model, Y, Z};

    const BACK: [f64; 3] = [0.0, -1.0, 0.0];

    /// The GPS bay floor leans by the requested tilt, front edge up.
    #[test]
    fn gps_bay_is_tilted() {
        for bay in ["m10-18mm", "m8-25mm"] {
            for tilt in [0.0_f64, 20.0, 45.0] {
                let r = request(&json!({"gps_bay": bay, "tilt_deg": tilt})).unwrap();
                let m = Model::new(&steps(&r, 0.0), 0);
                let cx = (r.standoff_spacing + r.standoff_diameter + 8.0) / 2.0;
                let floor = |y: f64| 80.0 - m.runs([cx, y, 80.0], [0.0, 0.0, -1.0], 80.0)[0].0;
                let slope = (floor(15.5) - floor(18.5)) / 3.0;
                assert!((slope - tilt.to_radians().tan()).abs() < 0.02, "{bay} {tilt}: slope {slope}");
                // One piece: solid from the bay floor down to the pod.
                assert_eq!(m.runs([cx, 17.0, 11.5], Z, floor(17.0) - 11.6).len(), 1);
            }
        }
    }

    /// Bulkhead wall thin enough for an SMA thread, with room for the nut and a way out for the cable.
    #[test]
    fn antenna_bores_open_into_the_cable_chamber() {
        for p in [json!({}), json!({"standoff_spacing": 18.0, "standoff_diameter": 6.0}), json!({"standoff_spacing": 36.0})] {
            let r = request(&p).unwrap();
            let m = Model::new(&steps(&r, 0.0), 0);
            let cx = (r.standoff_spacing + r.standoff_diameter + 8.0) / 2.0;
            let sma = m.runs([cx - 6.0 - 4.2, 30.0, 6.0], BACK, 20.0)[0];
            assert!((2.5..=4.0).contains(&(sma.1 - sma.0)), "{p}: bulkhead wall {sma:?}");
            for (dx, reach) in [(-6.0, 12.0), (6.0, 12.0)] {
                assert!(m.clear([cx + dx, 30.0, 6.0], BACK, 30.0 - 22.0 + reach - 0.6), "{p}: bore at {dx} is blind");
                assert!(m.clear([cx + dx, 11.0, -1.0], Z, 7.0), "{p}: cable cannot get out at {dx}");
            }
            // Nut across corners: 9.3 mm.
            for (dx, z) in [(-4.6, 6.0), (4.6, 6.0), (0.0, 10.6)] {
                assert!(m.clear([cx - 6.0 + dx, 14.0, z], Y, 4.0), "{p}: nut does not fit");
            }
            // The standoffs still have walls all round.
            for side in [-1.0, 1.0] {
                let x = cx + side * r.standoff_spacing / 2.0;
                let q = r.standoff_diameter / 2.0 + 0.5;
                assert!(m.solid([x, 6.0 + q, 6.0]) && m.solid([x - q, 6.0, 6.0]) && m.solid([x + q, 6.0, 6.0]), "{p}");
            }
        }
    }
}
