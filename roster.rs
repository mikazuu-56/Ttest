use crate::moves::{
    move_ak_df2, move_alisa_chainsaw_dash, move_alisa_f41, move_ewhf, move_jin_b21, move_jin_ff2,
    move_kazuya_hellsweep, move_low_kick, move_throw_1plus3, MoveData,
};
use crate::simulation::Fighter;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharacterId {
    Jin,
    Kazuya,
    Alisa,
    ArmorKing,
}

impl CharacterId {
    pub fn display_name(&self) -> &'static str {
        match self {
            CharacterId::Jin => "Jin Kazama",
            CharacterId::Kazuya => "Kazuya Mishima",
            CharacterId::Alisa => "Alisa Bosconovitch",
            CharacterId::ArmorKing => "Armor King",
        }
    }

    pub fn spawn(&self, x: f32, z: f32) -> Fighter {
        Fighter::new(self.display_name(), x, z)
    }

    pub fn move_list(&self) -> Vec<MoveData> {
        match self {
            CharacterId::Jin => vec![
                move_ewhf(),
                move_jin_b21(),
                move_jin_ff2(),
                move_low_kick(),
                move_throw_1plus3(),
            ],
            CharacterId::Kazuya => vec![
                move_ewhf(),
                move_kazuya_hellsweep(),
                move_low_kick(),
                move_throw_1plus3(),
            ],
            CharacterId::Alisa => vec![
                move_alisa_f41(),
                move_alisa_chainsaw_dash(),
                move_low_kick(),
                move_throw_1plus3(),
            ],
            CharacterId::ArmorKing => vec![
                move_ak_df2(),
                move_low_kick(),
                move_throw_1plus3(),
            ],
        }
    }
}
