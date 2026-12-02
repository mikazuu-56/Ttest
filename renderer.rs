use crate::simulation::{Fighter, FighterState, Stance};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Quat, Vec3};

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub color: [f32; 3],
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct CameraUniform {
    pub view_proj: [[f32; 4]; 4],
}

pub struct FighterVisual {
    pub model_matrix: Mat4,
    pub tint_color: [f32; 3],
}

pub fn compute_tekken_camera(p1: &Fighter, p2: &Fighter, aspect_ratio: f32) -> CameraUniform {
    let mid_x = (p1.x + p2.x) * 0.5;
    let mid_z = (p1.z + p2.z) * 0.5;
    let distance = (p2.x - p1.x).abs().clamp(2.2, 6.5);

    let eye = Vec3::new(mid_x, 1.65, mid_z + distance * 1.35);
    let target = Vec3::new(mid_x, 0.95, mid_z);
    let up = Vec3::Y;

    let view = Mat4::look_at_rh(eye, target, up);
    let proj = Mat4::perspective_rh(45.0_f32.to_radians(), aspect_ratio, 0.1, 100.0);

    CameraUniform {
        view_proj: (proj * view).to_cols_array_2d(),
    }
}

pub fn build_fighter_visual(fighter: &Fighter) -> FighterVisual {
    let pos_y = match fighter.state {
        FighterState::Launched => 1.15,
        FighterState::Bound => 0.45,
        _ => 0.0,
    };

    let scale_y = match fighter.stance {
        Stance::Crouching => 0.65,
        Stance::Standing => 1.0,
    };

    let translation = Vec3::new(fighter.x, pos_y, fighter.z);
    let scale = Vec3::new(0.55, 1.75 * scale_y, 0.55);
    let model_matrix = Mat4::from_scale_rotation_translation(scale, Quat::IDENTITY, translation);

    let tint_color = if fighter.is_in_rage() {
        [0.95, 0.18, 0.18]
    } else if matches!(
        fighter.state,
        FighterState::Hitstun | FighterState::Launched | FighterState::Bound
    ) {
        [1.0, 0.85, 0.2]
    } else {
        [0.25, 0.65, 0.95]
    };

    FighterVisual {
        model_matrix,
        tint_color,
    }
}
