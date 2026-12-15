use std::fmt::Display;
use std::num::NonZero;
use std::path::Path;

use carp::{Argument, Parser};

use crate::{EXIT_CODE_CLI, EXIT_CODE_GENERIC, EXIT_CODE_SUCCESS};

pub const HELP_TEXT: &str = concat!(
    "Usage: ",
    env!("CARGO_BIN_NAME"),
    " <arguments>

Arguments:
  -h, --help            Display the command's usage.
  -V, --version         Display the command's version.

  -d, --day <number>    Select a specific day. May be any integer between 1 and 25, inclusive.
  -p, --part <number>   Select the part to run. May be one of '1' or '2'.
  -x, --example         Use the example data instead of the user-specific data.
  -t, --timed           Record the elapsed runtime of the target program.
      --data-dir <path> Select the directory used to store data files. Defaults to './data/'."
);
pub const VERSION_TEXT: &str = concat!(env!("CARGO_PKG_NAME"), " ", env!("CARGO_PKG_VERSION"));

#[derive(Clone, Debug, Default)]
struct ArgumentsBuilder {
    day: Option<NonZero<u8>>,
    part: Option<Part>,
    example: Option<bool>,
    timed: Option<bool>,
    data_dir: Option<Box<str>>,
}

#[derive(Clone, Debug)]
pub struct Arguments {
    pub day: NonZero<u8>,
    pub part: Part,
    pub example: bool,
    pub timed: bool,
    pub data_dir: Box<Path>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    One,
    Two,
}

impl Display for Part {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Part::One => "1",
            Part::Two => "2",
        })
    }
}

pub fn parse_from_args() -> Result<Arguments, u8> {
    let arguments: Box<[_]> = std::env::args().skip(1).collect();

    self::parse_from_iter(arguments.iter().map(String::as_str))
}

pub fn parse_from_iter<'a, I>(iterator: I) -> Result<Arguments, u8>
where
    I: Iterator<Item = &'a str>,
{
    let mut parser = Parser::new(iterator);
    let mut arguments = ArgumentsBuilder::default();

    while let Some(argument_or_positional) = match parser.parse_next() {
        Ok(argument_or_positional) => argument_or_positional,
        Err(error) => return crate::code_err(EXIT_CODE_GENERIC, error),
    } {
        use carp::ArgumentOrPositional::{Argument, Positional};

        match argument_or_positional {
            Argument(next) => self::parse_next_argument(&mut parser, &mut arguments, next)?,
            Positional(next) => self::parse_next_positional(&mut parser, &mut arguments, next)?,
        }
    }

    let Some(day) = arguments.day else {
        return crate::code_err(EXIT_CODE_CLI, "missing required argument 'day'");
    };
    let Some(part) = arguments.part else {
        return crate::code_err(EXIT_CODE_CLI, "missing required argument 'part'");
    };
    let example = arguments.example.unwrap_or(false);
    let timed = arguments.timed.unwrap_or(false);
    let data_dir = Path::new(arguments.data_dir.as_deref().unwrap_or("./data/")).into();

    Ok(Arguments { day, part, example, timed, data_dir })
}

fn parse_next_argument<'a, I>(
    parser: &mut Parser<&'a str, I>,
    arguments: &mut ArgumentsBuilder,
    next: Argument<&'a str>,
) -> Result<(), u8>
where
    I: Iterator<Item = &'a str>,
{
    use carp::Argument::{Long, Short};

    #[inline]
    fn set<T>(field: &mut Option<T>, value: T) -> Result<(), u8> {
        _ = field.insert(value);

        Ok(())
    }

    match next {
        Short('h') | Long("help") => crate::code_err(EXIT_CODE_SUCCESS, HELP_TEXT),
        Short('V') | Long("version") => crate::code_err(EXIT_CODE_SUCCESS, VERSION_TEXT),

        Short('d') | Long("day") => match parser.parse_next_assigned_value() {
            Ok(Some(value)) => match value.parse::<NonZero<u8>>() {
                Ok(value) if value.get() <= 25 => set(&mut arguments.day, value),

                Ok(invalid) => crate::code_err(EXIT_CODE_CLI, format_args!("invalid day {invalid}: must be <= 25")),
                Err(error) => crate::code_err(EXIT_CODE_CLI, format_args!("invalid day {value}: {error}")),
            },

            Ok(None) => crate::code_err(EXIT_CODE_CLI, "missing day"),
            Err(error) => crate::code_err(EXIT_CODE_GENERIC, error),
        },
        Short('p') | Long("part") => match parser.parse_next_assigned_value() {
            Ok(Some("1")) => set(&mut arguments.part, Part::One),
            Ok(Some("2")) => set(&mut arguments.part, Part::Two),

            Ok(Some(invalid)) => crate::code_err(EXIT_CODE_CLI, format_args!("invalid part {invalid:?}")),
            Ok(None) => crate::code_err(EXIT_CODE_CLI, "missing part"),
            Err(error) => crate::code_err(EXIT_CODE_GENERIC, error),
        },
        Short('x') | Long("example") => set(&mut arguments.example, true),
        Short('t') | Long("timed") => set(&mut arguments.timed, true),

        invalid => crate::code_err(EXIT_CODE_CLI, format_args!("invalid argument '{invalid}'")),
    }
}

fn parse_next_positional<'a, I>(
    _parser: &mut Parser<&'a str, I>,
    _arguments: &mut ArgumentsBuilder,
    next: &'a str,
) -> Result<(), u8>
where
    I: Iterator<Item = &'a str>,
{
    crate::code_err(EXIT_CODE_CLI, format_args!("invalid positional {next:?}"))
}
