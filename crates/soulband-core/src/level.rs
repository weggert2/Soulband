//! The dungeon map: a flat grid of tiles plus the rooms carved into it.
//!
//! A `Level` owns its tiles in one row-major `Vec` (index `y * width + x`, computed only in
//! `idx`) and a `Vec<Room>` whose indices are the room ids stored on floor tiles. Positions are
//! `Pos` in tile coordinates; anything off the grid reads as absent rather than panicking, so
//! callers can probe neighbours near the border freely. Writes (`set`) do panic off the map,
//! because only generator code writes and an off-map write is a bug. `from_ascii`/`to_ascii`
//! exist for hand-written test fixtures and debugging. Generation itself lives in `levelgen`;
//! `generate` just delegates there, replacing the tiles and rooms in place.
//!
//! `Rect` is the shared axis-aligned rectangle used for room bounding boxes and iteration.
//!
//! # Rules
//!
//! - `test_default_size`                    A default-size level is `DEFAULT_WIDTH` by
//!                                          `DEFAULT_HEIGHT`, all walls with no room ids, and has
//!                                          no rooms.
//! - `test_fill_walls_resets_level`         `fill_walls` resets every tile to a wall and removes
//!                                          all rooms, keeping the size.
//! - `test_tile_type_is_passable`           Floor and door tiles are passable; walls are not.
//! - `test_generate`                        Generating a default-size level with a fixed seed does
//!                                          not panic.
//! - `test_in_bounds`                       The four corners are on the map and one step past any
//!                                          edge is off it.
//! - `test_idx`                             On-map positions map to row-major indices and off-map
//!                                          positions give `None`.
//! - `test_get_set`                         `get` returns what `set` wrote at the same slot, a wall
//!                                          elsewhere, and `None` off the map.
//! - `test_set_off_map_panics`              Writing a tile off the map panics.
//! - `test_is_open`                         `is_passable` is false off the map and on walls, true
//!                                          on floor and door.
//! - `test_is_border`                       `is_border` is true exactly on the outermost ring and
//!                                          false off the map.
//! - `test_positions`                       `positions` visits `width * height` tiles in row-major
//!                                          order, matching `idx`.
//! - `test_ascii_round_trip`                A map of walls, floors and doors round-trips through
//!                                          `from_ascii` and `to_ascii`, with no room ids.
//! - `test_from_ascii_ragged_panics`        `from_ascii` panics when the rows are not all the same
//!                                          length.
//! - `test_from_ascii_unknown_char_panics`  `from_ascii` panics on any character other than `#`,
//!                                          `.` or `+`.
//! - `test_rect_contains`                   A rectangle contains its four corners and none of the
//!                                          tiles one step outside them.
//! - `test_rect_positions`                  `Rect::positions` visits exactly its `width * height`
//!                                          tiles, all inside it, row by row.
//! - `test_rect_center`                     `Rect::center` is the middle tile of an odd-sized side
//!                                          and the lower/right of the two middle tiles of an
//!                                          even-sized side.
//! - `test_random_floor_pos_all_walls`      An all-wall level has no floor tile to pick, giving
//!                                          `None`.
//! - `test_random_floor_pos_skips_doors`    `random_floor_pos` never returns a door tile.
//! - `test_random_floor_pos_deterministic`  The same RNG state picks the same floor tile.

use crate::rng::GameRng;
use rand::seq::IndexedRandom;

use crate::levelgen::{self, GenerationReport};
use crate::pos::Pos;

/// type of terrain for a tile
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TileType {
    Wall,
    Floor,
    /// A doorway with a door in it; passable, with no open/closed state yet
    Door,
}

impl TileType {
    /// Returns true for tiles the player can walk onto (floor and door)
    pub fn is_passable(self) -> bool {
        match self {
            TileType::Floor | TileType::Door => true,
            TileType::Wall => false,
        }
    }
}

/// Index into `Level.rooms`; a room's id equals its position in that `Vec`
pub type RoomId = usize;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tile {
    pub tile_type: TileType,

    // Not all tiles are in rooms, if there is no id, it's a hallway (or other)
    pub room_id: Option<RoomId>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Circle {
    pub radius: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cross {
    pub horizontal_width: i32,
    pub horizontal_height: i32,
    pub vertical_width: i32,
    pub vertical_height: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum GeometricShape {
    /// A rectangle that fills the room's bounding box (so its size is not stored twice)
    Rectangle,
    Circle(Circle),
    Cross(Cross),
}

#[derive(Clone, Debug, PartialEq)]
pub enum RoomShape {
    Geometric(GeometricShape),
    Template(Vec<String>),
    Organic,
}

// The purpose of the room, e.g. Vault, MonsterPit, Shrine etc.
#[derive(Clone, Debug, PartialEq)]
pub enum RoomTheme {
    Normal,
    Vault,
    MonsterPit,
    Boss,
    Shrine,
    Lake,
    Chasm,
}

/// An axis-aligned rectangle of tiles: `x..x + width`, `y..y + height`
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    /// Returns true if `pos` is one of the rectangle's tiles
    ///
    /// * `pos` (`Pos`) - The position to check
    pub fn contains(self, pos: Pos) -> bool {
        pos.x >= self.x && pos.x <= self.right() && pos.y >= self.y && pos.y <= self.bottom()
    }

    /// Returns the centre tile, picking the lower/right of the two middle tiles when a side has
    /// even length (`x + width / 2` rounds towards the bottom-right)
    pub fn center(self) -> Pos {
        Pos::new(self.x + self.width / 2, self.y + self.height / 2)
    }

    /// Iterates over every tile in the rectangle, row by row
    pub fn positions(self) -> impl Iterator<Item = Pos> {
        (self.y..=self.bottom())
            .flat_map(move |y| (self.x..=self.right()).map(move |x| Pos::new(x, y)))
    }

    /// Returns the x coordinate of the last column
    pub fn right(self) -> i32 {
        self.x + self.width - 1
    }

    /// Returns the y coordinate of the last row
    pub fn bottom(self) -> i32 {
        self.y + self.height - 1
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Room {
    pub id: RoomId,
    pub shape: RoomShape,
    pub theme: RoomTheme,
    pub bounding_box: Rect,
}

pub struct Level {
    pub width: i32,
    pub height: i32,
    pub tiles: Vec<Tile>,
    pub rooms: Vec<Room>,
}

impl Level {
    // TODO: make these configurable.
    /// Width in tiles of a level made by `self.default_size()`
    pub const DEFAULT_WIDTH: i32 = 80;
    /// Height in tiles of a level made by `self.default_size()`
    pub const DEFAULT_HEIGHT: i32 = 30;

    /// Creates a level of the given size filled with walls and with no rooms
    ///
    /// * `width` (`i32`) - Level width in tiles
    /// * `height` (`i32`) - Level height in tiles
    pub fn new(width: i32, height: i32) -> Self {
        let mut level = Level {
            width,
            height,
            tiles: Vec::<Tile>::new(),
            rooms: Vec::<Room>::new(),
        };
        level.fill_walls();
        level
    }

    /// Creates a wall-filled level using the default dimensions (`DEFAULT_WIDTH` x `DEFAULT_HEIGHT`)
    pub fn default_size() -> Self {
        Level::new(Self::DEFAULT_WIDTH, Self::DEFAULT_HEIGHT)
    }

    /// Resets every tile to a wall with no room id and removes all rooms
    pub fn fill_walls(&mut self) {
        let wall = Tile {
            tile_type: TileType::Wall,
            room_id: None,
        };
        self.tiles.clear();
        self.tiles.resize((self.width * self.height) as usize, wall);
        self.rooms.clear();
    }

    /// Returns true if `pos` is on the map.
    ///
    /// * `pos` (`Pos`) - The position to check
    pub fn in_bounds(&self, pos: Pos) -> bool {
        pos.x >= 0 && pos.x < self.width && pos.y >= 0 && pos.y < self.height
    }

    /// Converts a grid position into an index into `tiles`, or `None` if it's off the map.
    ///
    /// Tiles are stored row by row in one flat `Vec`: skip `y` full rows, then step `x` along.
    /// This is the only place that formula should appear.
    ///
    /// * `pos` (`Pos`) - The position to convert
    pub fn idx(&self, pos: Pos) -> Option<usize> {
        if self.in_bounds(pos) {
            Some((pos.y * self.width + pos.x) as usize)
        } else {
            None
        }
    }

    /// Returns the tile at `pos`, or `None` if `pos` is off the map
    ///
    /// * `pos` (`Pos`) - The position to look up
    pub fn get(&self, pos: Pos) -> Option<Tile> {
        self.idx(pos).map(|i| self.tiles[i])
    }

    /// Overwrites the tile at `pos`
    ///
    /// * `pos` (`Pos`) - The position to write
    /// * `tile` (`Tile`) - The new tile
    ///
    /// # Panics
    ///
    /// Panics if `pos` is off the map. Only generator code writes tiles, so an off-map write is a bug.
    pub fn set(&mut self, pos: Pos, tile: Tile) {
        let i = self
            .idx(pos)
            .unwrap_or_else(|| panic!("Level::set: {pos:?} is off the map"));
        self.tiles[i] = tile;
    }

    /// Returns true if `pos` is on the map and its tile is an open tile (floor or door)
    ///
    /// * `pos` (`Pos`) - The position to check
    pub fn is_passable(&self, pos: Pos) -> bool {
        self.get(pos).is_some_and(|t| t.tile_type.is_passable())
    }

    /// Returns true if `pos` is on the outermost ring of tiles
    ///
    /// * `pos` (`Pos`) - The position to check
    pub fn is_border(&self, pos: Pos) -> bool {
        self.in_bounds(pos)
            && (pos.x == 0 || pos.y == 0 || pos.x == self.width - 1 || pos.y == self.height - 1)
    }

    /// Iterates over every position on the map, row by row
    pub fn positions(&self) -> impl Iterator<Item = Pos> {
        Rect {
            x: 0,
            y: 0,
            width: self.width,
            height: self.height,
        }
        .positions()
    }

    /// Renders the tiles as text: `#` wall, `.` floor, `+` door, one line per row
    ///
    /// Every row, including the last, ends with `\n`.
    pub fn to_ascii(&self) -> String {
        let mut out = String::with_capacity(((self.width + 1) * self.height) as usize);
        for pos in self.positions() {
            let tile = self
                .get(pos)
                .expect("positions() only yields on-map positions");
            out.push(match tile.tile_type {
                TileType::Wall => '#',
                TileType::Floor => '.',
                TileType::Door => '+',
            });
            if pos.x == self.width - 1 {
                out.push('\n');
            }
        }
        out
    }

    /// Builds a level from text (`#`, `.`, `+`); all rows must be the same length. No rooms are created.
    ///
    /// Every tile gets `room_id: None`. An empty slice gives a 0x0 level.
    ///
    /// * `rows` (`&[&str]`) - The map, top row first
    ///
    /// # Panics
    ///
    /// Panics if the rows have different lengths or contain any other character. This is only
    /// used for hand-written test fixtures, so bad input is a bug in the fixture.
    pub fn from_ascii(rows: &[&str]) -> Level {
        let width = rows.first().map_or(0, |row| row.chars().count());
        let mut level = Level::new(width as i32, rows.len() as i32);
        for (y, row) in rows.iter().enumerate() {
            let row_width = row.chars().count();
            assert!(
                row_width == width,
                "Level::from_ascii: row {y} has {row_width} characters, expected {width}"
            );
            for (x, c) in row.chars().enumerate() {
                let tile_type = match c {
                    '#' => TileType::Wall,
                    '.' => TileType::Floor,
                    '+' => TileType::Door,
                    _ => panic!("Level::from_ascii: unknown character {c:?} at ({x}, {y})"),
                };
                level.set(
                    Pos::new(x as i32, y as i32),
                    Tile {
                        tile_type,
                        room_id: None,
                    },
                );
            }
        }
        level
    }

    /// Generates a new layout in place (delegates to `levelgen::generate`)
    ///
    /// Existing tiles and rooms are replaced, so this can be called repeatedly to regenerate a
    /// level in place. The level's size is kept.
    ///
    /// * `rng` (`&mut GameRng`) - Seeded random number generator; the same seed gives the same level
    pub fn generate(&mut self, rng: &mut GameRng) -> GenerationReport {
        levelgen::generate(self, rng)
    }

    /// Picks a uniformly random floor tile (doors excluded), or `None` if there is none
    ///
    /// Deterministic for a given RNG state: candidates are collected in row-major order and one
    /// is drawn with a single RNG call.
    ///
    /// * `rng` (`&mut GameRng`) - Random number generator
    pub fn random_floor_pos(&self, rng: &mut GameRng) -> Option<Pos> {
        let floors: Vec<Pos> = self
            .positions()
            .filter(|&pos| {
                self.get(pos)
                    .is_some_and(|t| t.tile_type == TileType::Floor)
            })
            .collect();
        floors.choose(rng).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    const DEFAULT_SEED: u64 = 0;

    /// A default-size level is `DEFAULT_WIDTH` x `DEFAULT_HEIGHT`, all walls with no room ids, and has no rooms
    #[test]
    fn test_default_size() {
        let level: Level = Level::default_size();
        assert_eq!(level.width, Level::DEFAULT_WIDTH);
        assert_eq!(level.height, Level::DEFAULT_HEIGHT);
        assert_eq!(
            level.tiles.len(),
            (Level::DEFAULT_WIDTH * Level::DEFAULT_HEIGHT) as usize
        );
        assert!(level
            .tiles
            .iter()
            .all(|t| t.tile_type == TileType::Wall && t.room_id.is_none()));
        assert!(level.rooms.is_empty());
    }

    /// `fill_walls` resets carved tiles and removes rooms, keeping the size
    #[test]
    fn test_fill_walls_resets_level() {
        let mut level = Level::new(10, 5);
        level.tiles[7] = Tile {
            tile_type: TileType::Floor,
            room_id: Some(0),
        };
        level.rooms.push(Room {
            id: 0,
            shape: RoomShape::Geometric(GeometricShape::Rectangle),
            theme: RoomTheme::Normal,
            bounding_box: Rect {
                x: 7,
                y: 0,
                width: 1,
                height: 1,
            },
        });

        level.fill_walls();

        assert_eq!(level.tiles.len(), 50);
        assert!(level
            .tiles
            .iter()
            .all(|t| t.tile_type == TileType::Wall && t.room_id.is_none()));
        assert!(level.rooms.is_empty());
    }

    /// Floor and door tiles are passable; wall tiles are not
    #[test]
    fn test_tile_type_is_passable() {
        assert!(TileType::Floor.is_passable());
        assert!(TileType::Door.is_passable());
        assert!(!TileType::Wall.is_passable());
    }

    /// Generating a default-size level with a fixed seed doesn't panic
    #[test]
    fn test_generate() {
        let mut level: Level = Level::default_size();
        let mut rng: GameRng = GameRng::seed_from_u64(DEFAULT_SEED);
        level.generate(&mut rng);
    }

    /// Corners are in bounds; one step past any edge is out of bounds
    #[test]
    fn test_in_bounds() {
        let level = Level::new(10, 5);

        // Corners are on the map.
        assert!(level.in_bounds(Pos::new(0, 0)));
        assert!(level.in_bounds(Pos::new(9, 4)));

        // One step past any edge is off the map.
        assert!(!level.in_bounds(Pos::new(-1, 0)));
        assert!(!level.in_bounds(Pos::new(0, -1)));
        assert!(!level.in_bounds(Pos::new(10, 0)));
        assert!(!level.in_bounds(Pos::new(0, 5)));
    }

    /// Positions map to row-major indices; off-map positions give `None`
    #[test]
    fn test_idx() {
        let level = Level::new(10, 5);

        assert_eq!(level.idx(Pos::new(0, 0)), Some(0));
        assert_eq!(level.idx(Pos::new(9, 0)), Some(9)); // end of first row
        assert_eq!(level.idx(Pos::new(0, 1)), Some(10)); // start of second row
        assert_eq!(level.idx(Pos::new(3, 2)), Some(23)); // 2 * 10 + 3
        assert_eq!(level.idx(Pos::new(9, 4)), Some(49)); // last tile

        assert_eq!(level.idx(Pos::new(-1, 0)), None);
        assert_eq!(level.idx(Pos::new(10, 0)), None);
    }

    /// `get` returns what `set` wrote, and `None` off the map
    #[test]
    fn test_get_set() {
        let mut level = Level::new(10, 5);
        let floor = Tile {
            tile_type: TileType::Floor,
            room_id: Some(3),
        };
        level.set(Pos::new(3, 2), floor);

        assert_eq!(level.get(Pos::new(3, 2)), Some(floor));
        assert_eq!(level.tiles[23], floor); // same slot as `idx`
        assert_eq!(level.get(Pos::new(0, 0)).unwrap().tile_type, TileType::Wall);

        assert_eq!(level.get(Pos::new(-1, 0)), None);
        assert_eq!(level.get(Pos::new(0, 5)), None);
    }

    /// `set` panics when given an off-map position
    #[test]
    #[should_panic(expected = "off the map")]
    fn test_set_off_map_panics() {
        let mut level = Level::new(10, 5);
        level.set(
            Pos::new(10, 0),
            Tile {
                tile_type: TileType::Floor,
                room_id: None,
            },
        );
    }

    /// `is_open` is false off-map and on walls, and true on floor and door
    #[test]
    fn test_is_open() {
        let mut level = Level::new(10, 5);
        level.set(
            Pos::new(2, 2),
            Tile {
                tile_type: TileType::Floor,
                room_id: None,
            },
        );
        level.set(
            Pos::new(3, 2),
            Tile {
                tile_type: TileType::Door,
                room_id: None,
            },
        );

        assert!(level.is_passable(Pos::new(2, 2)));
        assert!(level.is_passable(Pos::new(3, 2)));
        assert!(!level.is_passable(Pos::new(4, 2))); // wall
        assert!(!level.is_passable(Pos::new(-1, 2)));
        assert!(!level.is_passable(Pos::new(10, 2)));
    }

    /// `is_border` is true exactly on the four edges
    #[test]
    fn test_is_border() {
        let level = Level::new(10, 5);
        for pos in level.positions() {
            let on_edge = pos.x == 0 || pos.y == 0 || pos.x == 9 || pos.y == 4;
            assert_eq!(level.is_border(pos), on_edge, "{pos:?}");
        }
        assert_eq!(
            level.positions().filter(|&p| level.is_border(p)).count(),
            26
        ); // 2*10 + 2*3

        // Off-map positions are not border tiles.
        assert!(!level.is_border(Pos::new(-1, 0)));
        assert!(!level.is_border(Pos::new(10, 4)));
    }

    /// `positions` visits `width * height` positions in row-major order, matching `idx`
    #[test]
    fn test_positions() {
        let level = Level::new(10, 5);
        let positions: Vec<Pos> = level.positions().collect();

        assert_eq!(positions.len(), 50);
        for (i, &pos) in positions.iter().enumerate() {
            assert_eq!(level.idx(pos), Some(i));
        }
    }

    /// A fixture with walls, floors and doors round-trips exactly through `from_ascii`/`to_ascii`
    #[test]
    fn test_ascii_round_trip() {
        let rows = ["#####", "#..+#", "#.#.#", "#####"];
        let level = Level::from_ascii(&rows);

        assert_eq!(level.width, 5);
        assert_eq!(level.height, 4);
        assert_eq!(
            level.get(Pos::new(1, 1)).unwrap().tile_type,
            TileType::Floor
        );
        assert_eq!(level.get(Pos::new(3, 1)).unwrap().tile_type, TileType::Door);
        assert_eq!(level.get(Pos::new(2, 2)).unwrap().tile_type, TileType::Wall);
        assert!(level.tiles.iter().all(|t| t.room_id.is_none()));
        assert!(level.rooms.is_empty());

        assert_eq!(level.to_ascii(), "#####\n#..+#\n#.#.#\n#####\n");
    }

    /// `from_ascii` panics when rows have different lengths
    #[test]
    #[should_panic(expected = "row 1 has 4 characters, expected 3")]
    fn test_from_ascii_ragged_panics() {
        Level::from_ascii(&["###", "#..#"]);
    }

    /// `from_ascii` panics on a character that isn't `#`, `.` or `+`
    #[test]
    #[should_panic(expected = "unknown character 'x' at (1, 0)")]
    fn test_from_ascii_unknown_char_panics() {
        Level::from_ascii(&["#x#"]);
    }

    /// A rect contains its four corners but not the tiles one step outside them
    #[test]
    fn test_rect_contains() {
        let rect = Rect {
            x: 2,
            y: 3,
            width: 4,
            height: 5,
        };
        assert_eq!(rect.right(), 5);
        assert_eq!(rect.bottom(), 7);

        // Corners are inside.
        assert!(rect.contains(Pos::new(2, 3)));
        assert!(rect.contains(Pos::new(5, 3)));
        assert!(rect.contains(Pos::new(2, 7)));
        assert!(rect.contains(Pos::new(5, 7)));

        // One step past each edge is outside.
        assert!(!rect.contains(Pos::new(1, 3)));
        assert!(!rect.contains(Pos::new(2, 2)));
        assert!(!rect.contains(Pos::new(6, 7)));
        assert!(!rect.contains(Pos::new(5, 8)));
    }

    /// `positions` visits exactly `width * height` tiles, all inside the rect, row by row
    #[test]
    fn test_rect_positions() {
        let rect = Rect {
            x: 2,
            y: 3,
            width: 4,
            height: 5,
        };
        let positions: Vec<Pos> = rect.positions().collect();

        assert_eq!(positions.len(), (rect.width * rect.height) as usize);
        assert!(positions.iter().all(|&p| rect.contains(p)));
        assert_eq!(positions[0], Pos::new(2, 3));
        assert_eq!(positions[1], Pos::new(3, 3)); // row-major: x varies fastest
        assert_eq!(*positions.last().unwrap(), Pos::new(5, 7));
    }

    /// The centre of an odd-sized rect is its middle tile; an even-sized side picks the lower/right
    /// of the two middle tiles
    #[test]
    fn test_rect_center() {
        let rect = Rect {
            x: 2,
            y: 3,
            width: 5,
            height: 3,
        };
        assert_eq!(rect.center(), Pos::new(4, 4));

        // Even width 4 (columns 2..=5) picks column 4, the right of the middle pair 3 and 4;
        // even height 2 (rows 3..=4) picks row 4, the lower of the pair.
        let even = Rect {
            x: 2,
            y: 3,
            width: 4,
            height: 2,
        };
        assert_eq!(even.center(), Pos::new(4, 4));
    }

    /// An all-wall level has no floor tile to pick
    #[test]
    fn test_random_floor_pos_all_walls() {
        let level = Level::new(10, 5);
        let mut rng = GameRng::seed_from_u64(DEFAULT_SEED);
        assert_eq!(level.random_floor_pos(&mut rng), None);
    }

    /// With one floor tile and one door, the floor tile is always chosen
    #[test]
    fn test_random_floor_pos_skips_doors() {
        let level = Level::from_ascii(&["####", "#.+#", "####"]);
        for seed in 0..100 {
            let mut rng = GameRng::seed_from_u64(seed);
            assert_eq!(level.random_floor_pos(&mut rng), Some(Pos::new(1, 1)));
        }
    }

    /// The same RNG state picks the same floor tile
    #[test]
    fn test_random_floor_pos_deterministic() {
        let mut level = Level::default_size();
        level.generate(&mut GameRng::seed_from_u64(DEFAULT_SEED));
        let a = level.random_floor_pos(&mut GameRng::seed_from_u64(7));
        let b = level.random_floor_pos(&mut GameRng::seed_from_u64(7));
        assert!(a.is_some());
        assert_eq!(a, b);
        assert_eq!(level.get(a.unwrap()).unwrap().tile_type, TileType::Floor);
    }
}
