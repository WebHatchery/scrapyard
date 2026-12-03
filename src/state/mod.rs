mod game_actions; // Player actions (impl GameState)
mod game_persistence; // Save/load (impl GameState)
pub mod game_state;
mod game_update; // Update logic (impl GameState)
pub mod persistence;
pub mod profile;
pub mod tutorial;

pub use game_state::{EngineState, GamePhase, GameState, ViewMode};

use crate::simulation::events::{EventBus, UIEvent};

pub fn process_ui_events(state: &mut GameState, events: &mut EventBus) {
    for event in events.drain_ui() {
        match event {
            UIEvent::StartGame => {
                state.start_new_game();
            }
            UIEvent::ReturnToMenu => {
                state.phase = GamePhase::Menu;
            }
            UIEvent::Pause => macroquad_toolkit::menu::open(),
            UIEvent::Repair(x, y) => {
                state.attempt_repair(x, y, events);
            }
            UIEvent::Upgrade(x, y) => {
                state.attempt_upgrade(x, y, events);
            }
            UIEvent::Toggle(x, y) => {
                state.toggle_module(x, y);
            }
            UIEvent::PurchaseUpgrade(id) => {
                if state.phase == GamePhase::Victory {
                    state.phase = GamePhase::InterRound;
                    state.sync_upgrades_from_profile();
                } else {
                    state.purchase_upgrade(&id);
                }
            }
            UIEvent::NextRound => {
                state.start_new_game();
            }
            UIEvent::SaveGame(slot) => {
                if let Err(e) = state.save_to_slot(slot) {
                    eprintln!("Failed to save: {}", e);
                }
            }
            UIEvent::LoadGame(slot) => {
                if let Ok(loaded) = GameState::load_from_slot(slot) {
                    *state = loaded;
                } else {
                    eprintln!("Failed to load slot {}", slot);
                }
            }
            UIEvent::ExitGame => macroquad_toolkit::menu::quit_game(),
        }
    }
}
