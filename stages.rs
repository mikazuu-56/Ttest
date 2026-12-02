use crate::simulation::{Fighter, FighterState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageId {
    FallenColony,
    UrbanWarZone,
    MysticalForest,
}

#[derive(Debug, Clone, Copy)]
pub struct StageConfig {
    pub name: &'static str,
    pub min_x: f32,
    pub max_x: f32,
    pub has_breakable_floor: bool,
    pub floor_broken: bool,
}

impl StageId {
    pub fn config(&self) -> StageConfig {
        match self {
            StageId::FallenColony => StageConfig {
                name: "Fallen Colony",
                min_x: -4.2,
                max_x: 4.2,
                has_breakable_floor: true,
                floor_broken: false,
            },
            StageId::UrbanWarZone => StageConfig {
                name: "Urban War Zone",
                min_x: -4.5,
                max_x: 4.5,
                has_breakable_floor: false,
                floor_broken: false,
            },
            StageId::MysticalForest => StageConfig {
                name: "Mystical Forest",
                min_x: -6.0,
                max_x: 6.0,
                has_breakable_floor: false,
                floor_broken: false,
            },
        }
    }
}

pub fn check_floor_break(frame: u64, stage: &mut StageConfig, defender: &mut Fighter) {
    if stage.has_breakable_floor && !stage.floor_broken && defender.state == FighterState::Bound {
        stage.floor_broken = true;
        defender.hp = (defender.hp - 10.0).max(0.0);
        defender.stun_remaining += 25;
        println!(
            "F{:03} | FLOOR BREAK! Lantai {} jebol! {} jatuh ke lantai bawah (-10.0 dmg, +25f stun)",
            frame, stage.name, defender.name
        );
    }
}
