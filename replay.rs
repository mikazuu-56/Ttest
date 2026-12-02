use crate::moves::AttackButton;
use crate::simulation::Direction;

#[derive(Debug, Clone, Copy)]
pub struct ReplayEvent {
    pub frame: u64,
    pub player: u8,
    pub move_name: Option<&'static str>,
    pub direction: Option<Direction>,
    pub button: Option<AttackButton>,
}

#[derive(Debug, Default)]
pub struct ReplayRecorder {
    pub events: Vec<ReplayEvent>,
}

impl ReplayRecorder {
    pub fn new() -> Self {
        Self {
            events: Vec::new(),
        }
    }

    pub fn record_move(&mut self, frame: u64, player: u8, move_name: &'static str) {
        self.events.push(ReplayEvent {
            frame,
            player,
            move_name: Some(move_name),
            direction: None,
            button: None,
        });
    }

    pub fn record_input(
        &mut self,
        frame: u64,
        player: u8,
        direction: Direction,
        button: Option<AttackButton>,
    ) {
        self.events.push(ReplayEvent {
            frame,
            player,
            move_name: None,
            direction: Some(direction),
            button,
        });
    }

    pub fn print_summary(&self) {
        println!("\n=== REPLAY LOG ({} event terekam) ===", self.events.len());
        for ev in &self.events {
            if let Some(m) = ev.move_name {
                println!("Frame {:03} | P{} -> Jurus: {}", ev.frame, ev.player, m);
            } else {
                println!(
                    "Frame {:03} | P{} -> Dir: {:?}, Tombol: {:?}",
                    ev.frame, ev.player, ev.direction, ev.button
                );
            }
        }
    }
}
