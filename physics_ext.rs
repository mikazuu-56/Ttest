use crate::simulation::{Fighter, FighterState};

pub const MIN_BODY_SEPARATION_X: f32 = 0.65;
pub const MIN_BODY_SEPARATION_Z: f32 = 0.55;

pub fn is_counter_hit(defender: &Fighter) -> bool {
    if defender.state == FighterState::Attacking {
        if let Some(def_move) = defender.current_move {
            return defender.state_frame < def_move.startup;
        }
    }
    false
}

pub fn resolve_pushbox(p1: &mut Fighter, p2: &mut Fighter) {
    if p1.is_airborne() || p2.is_airborne() {
        return;
    }

    let dx = p2.x - p1.x;
    let abs_dx = dx.abs();
    if abs_dx < MIN_BODY_SEPARATION_X {
        let overlap = (MIN_BODY_SEPARATION_X - abs_dx) * 0.5;
        if dx >= 0.0 {
            p1.x -= overlap;
            p2.x += overlap;
        } else {
            p1.x += overlap;
            p2.x -= overlap;
        }
    }

    let dz = p2.z - p1.z;
    let abs_dz = dz.abs();
    if abs_dz < MIN_BODY_SEPARATION_Z {
        let overlap = (MIN_BODY_SEPARATION_Z - abs_dz) * 0.5;
        if dz >= 0.0 {
            p1.z -= overlap;
            p2.z += overlap;
        } else {
            p1.z += overlap;
            p2.z -= overlap;
        }
    }
}
