use std::fmt::Display;
use std::process::ExitCode;
use std::time::Instant;

mod arguments;
mod program;

pub(crate) const EXIT_CODE_SUCCESS: u8 = 0;
pub(crate) const EXIT_CODE_GENERIC: u8 = 1;
pub(crate) const EXIT_CODE_CLI: u8 = 2;

fn main() -> ExitCode {
    let arguments = match self::arguments::parse_from_args() {
        Ok(arguments) => arguments,
        Err(code) => return ExitCode::from(code),
    };

    let Some(program) = self::program::PROGRAMS.get(arguments.day.get() as usize - 1) else {
        return ExitCode::from(crate::code(
            EXIT_CODE_GENERIC,
            format_args!("day {} is not implemented", arguments.day),
        ));
    };

    let Some(entrypoint) = (match arguments.part {
        arguments::Part::One => program.part_1,
        arguments::Part::Two => program.part_2,
    }) else {
        return ExitCode::from(crate::code(
            EXIT_CODE_GENERIC,
            format_args!("part {} is not implemented", arguments.part),
        ));
    };

    let filepath = arguments.data_dir.join(format!(
        "{:02}{}.txt", //
        arguments.day,
        if arguments.example { "-example" } else { "" }
    ));

    if arguments.timed {
        let instant = Instant::now();
        let code = entrypoint(&filepath);
        let duration = instant.elapsed();

        eprintln!("\nelapsed time: {duration:?}");

        ExitCode::from(code)
    } else {
        ExitCode::from(entrypoint(&filepath))
    }
}

#[inline]
pub(crate) fn code<D>(code: u8, message: D) -> u8
where
    D: Display,
{
    eprintln!("{message}");

    code
}

#[inline]
pub(crate) fn code_err<T, D>(code: u8, message: D) -> Result<T, u8>
where
    D: Display,
{
    eprintln!("{message}");

    Err(code)
}
