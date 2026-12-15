use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::{EXIT_CODE_GENERIC, EXIT_CODE_SUCCESS};

fn parse(filepath: &Path) -> Result<Box<[u16]>, u8> {
    let reader = match File::open(filepath) {
        Ok(file) => BufReader::new(file),
        Err(error) => return crate::code_err(EXIT_CODE_GENERIC, error),
    };

    // My input was ~2000 lines, so I'll assume that this is constant.
    //
    // We won't actually *have* all 2000 entries in this list, but it's fine to over-allocate here.
    // I think that the roughly 4 kilobytes of memory usage will be acceptable.
    let mut identifiers = Vec::with_capacity(2000);
    let mut counts = BTreeMap::new();

    for result in reader.lines() {
        let current_line = match result {
            Ok(current_line) => current_line,
            Err(error) => return crate::code_err(EXIT_CODE_GENERIC, error),
        };
        let identifier = match current_line.parse::<u16>() {
            Ok(identifier) => identifier,
            Err(error) => return crate::code_err(EXIT_CODE_GENERIC, error),
        };

        if let Some(count) = counts.get_mut(&identifier) {
            *count += 1;
        } else {
            // There will never be more than 2,000 of a single identifier, assuming that input counts are the same for
            // every user.
            counts.insert(identifier, 1_u16);
            identifiers.push(identifier);
        }
    }

    identifiers.sort_by_key(|identifier| counts.get(identifier).copied().unwrap_or(0));

    Ok(identifiers.into_boxed_slice())
}

pub fn part_1(filepath: &Path) -> u8 {
    match self::parse(filepath) {
        Ok(identifiers) => crate::code(
            EXIT_CODE_SUCCESS,
            format_args!("{}", identifiers[identifiers.len() - 3 ..].iter().copied().fold(1, |a, b| a * b as u64)),
        ),
        Err(code) => code,
    }
}

pub fn part_2(filepath: &Path) -> u8 {
    match self::parse(filepath) {
        Ok(unique) => crate::code(
            EXIT_CODE_SUCCESS,
            format_args!("{}", unique[.. 3].iter().copied().fold(1, |a, b| a * b as u64)),
        ),
        Err(code) => code,
    }
}
