use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Empty,
    Ground,
    Brick,
    MultiCoinBrick(u8),
    StarBrick,
    QuestionCoin,
    QuestionPowerup,
    Hidden1Up,
    PipeTopLeft,
    PipeTopRight,
    PipeBodyLeft,
    PipeBodyRight,
    HardBlock,
    FlagPole,
    FlagTop,
    CastleWall,
    CastleDoor,
    Used,
    SidePipe,
}
impl Tile {
    pub fn from_char(c: char) -> Self {
        use Tile::*;
        match c {
            '#' => Ground,
            'B' => Brick,
            'C' => MultiCoinBrick(10),
            'S' => StarBrick,
            '?' => QuestionCoin,
            'M' => QuestionPowerup,
            '1' => Hidden1Up,
            '[' => PipeTopLeft,
            ']' => PipeTopRight,
            '(' => PipeBodyLeft,
            ')' => PipeBodyRight,
            'X' => HardBlock,
            '|' => FlagPole,
            'F' => FlagTop,
            'D' => CastleWall,
            'O' => CastleDoor,
            '=' => SidePipe,
            _ => Empty,
        }
    }
    pub fn solid(self) -> bool {
        !matches!(
            self,
            Self::Empty | Self::FlagTop | Self::FlagPole | Self::CastleDoor | Self::Hidden1Up
        )
    }
}
pub type Map = BTreeMap<(i32, i32), Tile>;

// Координаты объектов в исходных единицах World11JSON (8 на блок).
pub const SNOWMEN: [(i32, i32); 16] = [
    (176, 8),
    (340, 8),
    (412, 8),
    (422, 8),
    (640, 72),
    (656, 72),
    (776, 8),
    (788, 8),
    (912, 8),
    (924, 8),
    (992, 8),
    (1008, 8),
    (1024, 8),
    (1040, 8),
    (1392, 8),
    (1404, 8),
];
pub const ENTRANCE: i32 = 456 * 2 + 16;
pub const EXIT: i32 = 1304 * 2 + 16;
pub const SIDE_PIPE: i32 = 104 * 2;
pub const DOOR: i32 = 204 * 16 + 8;
pub const FLAG: i32 = 1580 * 2;

fn parse(text: &str) -> Map {
    let mut map = Map::new();
    for (row, line) in text.lines().enumerate() {
        for (column, c) in line.chars().enumerate() {
            let tile = Tile::from_char(c);
            if tile != Tile::Empty {
                map.insert((column as i32, row as i32), tile);
            }
        }
    }
    map
}
pub fn load() -> Map {
    parse(include_str!("../assets/level.txt"))
}
pub fn underground() -> Map {
    parse(include_str!("../assets/underground.txt"))
}
