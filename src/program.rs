use std::path::Path;

mod day_1;

pub type Entrypoint = fn(&Path) -> u8;

#[derive(Clone, Copy, Debug)]
pub struct Program {
    pub part_1: Option<Entrypoint>,
    pub part_2: Option<Entrypoint>,
}

pub const PROGRAMS: [Program; 1] = [
    Program { part_1: Some(self::day_1::part_1), part_2: Some(self::day_1::part_2) }, //
];
