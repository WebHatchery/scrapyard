use crate::ship::interior::Room;
use crate::simulation::constants::*;
use crate::simulation::events::{EventBus, UIEvent};
use crate::state::{GameState, ViewMode};
use crate::ui::input_manager::{InputManager, InputState};
use macroquad::prelude::*;

impl InputManager {
    pub fn handle_gameplay_input(
        &mut self,
        input: &InputState,
        state: &mut GameState,
        events: &mut EventBus,
    ) {
        // Tab toggles view mode
        if input.tab_pressed {
            state.view_mode = match state.view_mode {
                ViewMode::Interior => ViewMode::Exterior,
                ViewMode::Exterior => ViewMode::Interior,
            };
        }

        // P opens the shared pause menu (Escape opens it via the toolkit).
        if input.pause_pressed {
            events.push_ui(UIEvent::Pause);
            return;
        }

        self.handle_power_routing_input(input, state, events);

        // View-specific input
        if state.view_mode == ViewMode::Interior {
            self.handle_interior_input(input, state, events);
        }
    }

    fn handle_interior_input(
        &mut self,
        input: &InputState,
        state: &mut GameState,
        events: &mut EventBus,
    ) {
        self.handle_scrap_gathering(state, events);

        if input.interact_pressed {
            self.handle_interact(state, events);
        }
    }

    fn handle_power_routing_input(
        &self,
        input: &InputState,
        state: &mut GameState,
        events: &mut EventBus,
    ) {
        let keys = [
            KeyCode::Key1,
            KeyCode::Key2,
            KeyCode::Key3,
            KeyCode::Key4,
            KeyCode::Key5,
            KeyCode::Key6,
            KeyCode::Key7,
            KeyCode::Key8,
        ];

        for (slot, key) in keys.iter().enumerate() {
            if is_key_pressed(*key) && state.toggle_route_slot(slot, events) {
                state.advance_tutorial_after_power_route();
                return;
            }
        }

        if input.base.left_click {
            if let Some(slot) = route_slot_at(input.base.mouse_pos) {
                if state.toggle_route_slot(slot, events) {
                    state.advance_tutorial_after_power_route();
                }
            }
        }
    }

    fn handle_scrap_gathering(&self, state: &mut GameState, events: &mut EventBus) {
        // Cancel gathering if not holding E or moving
        if !is_key_down(KeyCode::E) || state.player.velocity.length() >= 0.1 {
            state.gathering_target = None;
            state.gathering_timer = 0.0;
            return;
        }

        // Find nearest scrap pile if not already targeting one
        if state.gathering_target.is_none() {
            state.gathering_target = self.find_nearest_scrap_pile(state);
        }

        // Process gathering progress
        let Some(target_idx) = state.gathering_target else {
            return;
        };
        if target_idx >= state.scrap_piles.len() {
            return;
        };

        state.gathering_timer += get_frame_time();
        if state.gathering_timer < GATHERING_TIME_SECONDS {
            return;
        };

        // Complete gathering
        let mut amount = state.scrap_piles[target_idx].amount;
        let bonus_pct =
            state.upgrades.get_level("scrap_efficiency") as f32 * SCRAP_EFFICIENCY_BONUS;
        amount = (amount as f32 * (1.0 + bonus_pct)) as i32;

        state.resources.add_scrap(amount);
        state.scrap_piles[target_idx].active = false;
        // Scavenging spends the startup calm — the more you take, the sooner they come.
        state.startup_grace = (state.startup_grace - STARTUP_GRACE_REDUCE_PER_SCRAP).max(0.0);
        events.push_ui(UIEvent::Toggle(0, 0));
        state.gathering_target = None;
        state.gathering_timer = 0.0;
    }

    fn find_nearest_scrap_pile(&self, state: &GameState) -> Option<usize> {
        let mut nearest = None;
        let mut min_dist = INTERACTION_RANGE;

        for (i, pile) in state.scrap_piles.iter().enumerate() {
            if !pile.active {
                continue;
            }
            let d = pile.position.distance(state.player.position);
            if d < min_dist {
                min_dist = d;
                nearest = Some(i);
            }
        }
        nearest
    }

    fn handle_interact(&self, state: &mut GameState, events: &mut EventBus) {
        // Advance from welcome step on first E press
        if state.tutorial_state.is_welcome() {
            state.tutorial_state.advance(&state.tutorial_config);
            return;
        }

        // Allow dismissing the final "complete" step with E
        if let Some(step) = state.tutorial_state.current_step(&state.tutorial_config) {
            if step.id == "complete" {
                state.tutorial_state.advance(&state.tutorial_config);
                return;
            }
        }

        // Find room player is in
        let Some(room_idx) = state
            .interior
            .rooms
            .iter()
            .position(|r: &Room| r.contains(state.player.position))
        else {
            return;
        };

        let room = &state.interior.rooms[room_idx];

        // If standing on an unrepaired point, repair it.
        if let Some(point_idx) = room.repair_point_at(state.player.position) {
            if !room.repair_points[point_idx].repaired {
                if state.attempt_interior_repair(room_idx, point_idx, events) {
                    state.advance_tutorial_after_repair(room_idx);
                }
                return;
            }
        }

        // Otherwise, a finished weapon/shield room can be upgraded in-run for scrap.
        state.attempt_interior_upgrade(room_idx, events);
    }
}

fn route_slot_at(mouse_pos: Vec2) -> Option<usize> {
    let x = 12.0;
    let y = 92.0;
    let w = 286.0;
    let row_h = 28.0;
    let first_row_y = y + 46.0;
    if mouse_pos.x < x || mouse_pos.x > x + w || mouse_pos.y < first_row_y {
        return None;
    }
    let slot = ((mouse_pos.y - first_row_y) / row_h).floor() as usize;
    if slot < 8 {
        Some(slot)
    } else {
        None
    }
}
