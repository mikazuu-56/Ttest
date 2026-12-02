#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitLevel {
    High,
    Mid,
    Low,
    Throw,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackButton {
    LeftPunch,   // 1
    RightPunch,  // 2
    LeftKick,    // 3
    RightKick,   // 4
    BothPunches, // 1+2
}

#[derive(Debug, Clone, Copy)]
pub struct MoveData {
    pub name: &'static str,
    pub hit_level: HitLevel,
    pub startup: u32,
    pub active: u32,
    pub recovery: u32,
    pub damage: f32,
    pub hit_advantage: i32,
    pub block_advantage: i32,
    pub range_x: f32,
    pub tracking_z: f32,
    pub launches: bool,
    pub causes_bound: bool,
    pub break_button: Option<AttackButton>,
}

pub fn move_ewhf() -> MoveData {
    MoveData {
        name: "Electric Wind Hook Fist (f,n,d,df+2)",
        hit_level: HitLevel::High,
        startup: 14,
        active: 2,
        recovery: 20,
        damage: 25.0,
        hit_advantage: 35,
        block_advantage: 5,
        range_x: 1.5,
        tracking_z: 0.25,
        launches: true,
        causes_bound: false,
        break_button: None,
    }
}

pub fn move_jin_b21() -> MoveData {
    MoveData {
        name: "Savage Sword / Bound Ender (b+2,1)",
        hit_level: HitLevel::Mid,
        startup: 15,
        active: 2,
        recovery: 22,
        damage: 21.0,
        hit_advantage: 28,
        block_advantage: -9,
        range_x: 1.6,
        tracking_z: 0.30,
        launches: false,
        causes_bound: true,
        break_button: None,
    }
}

pub fn move_jin_ff2() -> MoveData {
    MoveData {
        name: "Demon Paw (f,f+2)",
        hit_level: HitLevel::Mid,
        startup: 14,
        active: 2,
        recovery: 21,
        damage: 24.0,
        hit_advantage: 15,
        block_advantage: -8,
        range_x: 2.0,
        tracking_z: 0.25,
        launches: false,
        causes_bound: false,
        break_button: None,
    }
}

pub fn move_throw_1plus3() -> MoveData {
    MoveData {
        name: "Over the Shoulder Reverse (1+3)",
        hit_level: HitLevel::Throw,
        startup: 12,
        active: 2,
        recovery: 20,
        damage: 35.0,
        hit_advantage: 0,
        block_advantage: 0,
        range_x: 1.1,
        tracking_z: 0.20,
        launches: false,
        causes_bound: false,
        break_button: Some(AttackButton::LeftPunch),
    }
}

pub fn move_alisa_f41() -> MoveData {
    MoveData {
        name: "Boot Cutter / Bound (f+4,1)",
        hit_level: HitLevel::Mid,
        startup: 16,
        active: 2,
        recovery: 21,
        damage: 22.0,
        hit_advantage: 26,
        block_advantage: -7,
        range_x: 1.7,
        tracking_z: 0.30,
        launches: false,
        causes_bound: true,
        break_button: None,
    }
}

pub fn move_ak_df2() -> MoveData {
    MoveData {
        name: "Dark Upper (df+2)",
        hit_level: HitLevel::Mid,
        startup: 15,
        active: 2,
        recovery: 22,
        damage: 20.0,
        hit_advantage: 34,
        block_advantage: -8,
        range_x: 1.4,
        tracking_z: 0.25,
        launches: true,
        causes_bound: false,
        break_button: None,
    }
}

pub fn move_low_kick() -> MoveData {
    MoveData {
        name: "Low Kick (d+4)",
        hit_level: HitLevel::Low,
        startup: 16,
        active: 2,
        recovery: 19,
        damage: 14.0,
        hit_advantage: 2,
        block_advantage: -12,
        range_x: 1.4,
        tracking_z: 0.20,
        launches: false,
        causes_bound: false,
        break_button: None,
    }
}

pub fn move_kazuya_hellsweep() -> MoveData {
    MoveData {
        name: "Dragon Uppercut / Hellsweep (f,n,d,df+4)",
        hit_level: HitLevel::Low,
        startup: 16,
        active: 2,
        recovery: 23,
        damage: 18.0,
        hit_advantage: 26,
        block_advantage: -23,
        range_x: 1.5,
        tracking_z: 0.25,
        launches: true,
        causes_bound: false,
        break_button: None,
    }
}

pub fn move_alisa_chainsaw_dash() -> MoveData {
    MoveData {
        name: "Twin Chainsaw Sweep (f,f+3+4)",
        hit_level: HitLevel::Mid,
        startup: 18,
        active: 3,
        recovery: 22,
        damage: 26.0,
        hit_advantage: 24,
        block_advantage: -6,
        range_x: 2.2,
        tracking_z: 0.35,
        launches: false,
        causes_bound: true,
        break_button: None,
    }
}
