pub mod ai_difficulty;
pub mod command_matcher;
pub mod frame_audio;
pub mod hud_config;
pub mod match_system;
pub mod moves;
pub mod physics_ext;
pub mod practice;
pub mod practice_demo;
pub mod renderer;
pub mod replay;
pub mod replay_io;
pub mod roster;
pub mod simulation;
pub mod stages;

use moves::AttackButton;
use simulation::Direction;

pub fn map_touch_to_tekken_input(
    norm_x: f32,
    norm_y: f32,
) -> (Direction, Option<AttackButton>) {
    if norm_x < 0.45 {
        if norm_y < 0.35 {
            return (Direction::SidestepUp, None);
        } else if norm_y > 0.75 {
            return (Direction::Down, None);
        } else if norm_x > 0.25 {
            return (Direction::Forward, None);
        } else {
            return (Direction::Back, None);
        }
    }

    if norm_x >= 0.55 {
        let btn = match (norm_x < 0.77, norm_y < 0.55) {
            (true, true) => AttackButton::LeftPunch,
            (false, true) => AttackButton::RightPunch,
            (true, false) => AttackButton::LeftKick,
            (false, false) => AttackButton::RightKick,
        };
        return (Direction::Neutral, Some(btn));
    }

    (Direction::Neutral, None)
}
