use super::*;

#[test]
fn all_variants_load_valid_geometry() {
    let base = ShipInterior::for_variant(0);
    assert!(!base.rooms.is_empty(), "base layout should have rooms");

    for variant in 0..ShipInterior::VARIANT_COUNT {
        let ship = ShipInterior::for_variant(variant);
        let start = ship
            .rooms
            .iter()
            .find(|room| room.id == ship.player_start_room)
            .unwrap();
        assert_eq!(ship.player_start_position(), start.center());
        // Mirroring must preserve the room set and module wiring.
        assert_eq!(ship.rooms.len(), base.rooms.len());
        for room in &ship.rooms {
            assert!(room.x >= -0.5 && room.x + room.width <= ship.width + 0.5);
            assert!(room.y >= -0.5 && room.y + room.height <= ship.height + 0.5);
            // Repair points stay inside their room after mirroring.
            for rp in &room.repair_points {
                assert!(rp.x >= 0.0 && rp.x <= room.width);
                assert!(rp.y >= 0.0 && rp.y <= room.height);
            }
        }
    }
}

#[test]
fn authored_start_room_is_used_and_invalid_references_are_rejected() {
    let source = macroquad_toolkit::include_json_str!("../../../assets/ships/starter_ship.json");
    let mut value: serde_json::Value = serde_json::from_str(source).unwrap();
    value["player_start_room"] = 0.into();
    let ship = ShipInterior::from_json(&value.to_string()).ok().unwrap();
    assert_eq!(
        ship.player_start_position(),
        ship.rooms
            .iter()
            .find(|room| room.id == 0)
            .unwrap()
            .center()
    );
    value["player_start_room"] = 9999.into();
    assert!(ShipInterior::from_json(&value.to_string())
        .err()
        .unwrap()
        .contains("player_start_room 9999"));
}

#[test]
fn variants_actually_differ() {
    let base = ShipInterior::for_variant(0);
    let mirrored = ShipInterior::for_variant(1);
    // At least one room should have moved under the horizontal mirror.
    let moved = base
        .rooms
        .iter()
        .zip(mirrored.rooms.iter())
        .any(|(a, b)| (a.x - b.x).abs() > 0.5);
    assert!(moved, "horizontal mirror should reposition rooms");
}
