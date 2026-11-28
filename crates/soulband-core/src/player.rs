use crate::entity::Entity;
use crate::pos::Pos;
use crate::sprite::{Rgb, Sprite};

pub struct Player {
    pub entity: Entity,
}

impl Player {
    /// Creates a new player at `pos` with the default sprite: a 1x1 white `@`
    ///
    /// * `pos` (`Pos`) - The player's starting position
    pub fn new(pos: Pos) -> Self {
        Player {
            entity: Entity {
                pos,
                width: 1,
                height: 1,
                sprite: Sprite {
                    glyph: '@',
                    color: Rgb::WHITE,
                    tile_id: 391,
                },
            },
        }
    }
}
