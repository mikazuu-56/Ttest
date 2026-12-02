use crate::moves::MoveData;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SfxEvent {
    Whiff,
    LightHit,
    HeavyLaunchHit,
    GuardBlock,
    BoundImpact,
    WallSplatImpact,
    FloorBreakCrash,
    ThrowGrab,
    ThrowBreakSuccess,
    LowParryClang,
    RageActivated,
    RoundKo,
}

#[derive(Debug, Clone, Copy)]
pub struct FrameDataOverlay {
    pub move_name: &'static str,
    pub startup: u32,
    pub on_block: i32,
    pub on_hit: i32,
    pub punishable_on_block: bool,
}

impl FrameDataOverlay {
    pub fn from_move(m: &MoveData) -> Self {
        Self {
            move_name: m.name,
            startup: m.startup,
            on_block: m.block_advantage,
            on_hit: m.hit_advantage,
            punishable_on_block: m.block_advantage <= -10,
        }
    }

    pub fn format_bar(&self) -> String {
        let punish_tag = if self.punishable_on_block {
            " [PUNISHABLE!]"
        } else if self.on_block >= 0 {
            " [PLUS/SAFE]"
        } else {
            " [SAFE]"
        };

        format!(
            "Move: {} | i{} | Block: {:+} | Hit: {:+}{}",
            self.move_name, self.startup, self.on_block, self.on_hit, punish_tag
        )
    }
}

#[derive(Debug, Default)]
pub struct AudioQueue {
    pub pending_sfx: Vec<SfxEvent>,
}

impl AudioQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, sfx: SfxEvent) {
        self.pending_sfx.push(sfx);
    }

    pub fn drain_frame(&mut self) -> Vec<SfxEvent> {
        std::mem::take(&mut self.pending_sfx)
    }
}
