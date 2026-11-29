//! Command-line options for the game binary; run with `cargo run -- [options]`
//!
//! Display settings such as ASCII or graphics are not options: they are toggled in the game
//! (Options menu) and live on the App.
//!
//! # Rules
//!
//! - `no_args_gives_defaults`      With no arguments wizard mode is off and there is no seed (the
//!                                 game then seeds from the clock).
//! - `wizard_flag_long_and_short`  `--wizard` and `-W` both turn wizard mode on.
//! - `seed_flag_long_and_short`    `--seed N`, `--seed=N`, `-s N` and `-sN` all set the seed, for
//!                                 any N from 0 to `u64::MAX`, before or after `--wizard`.
//! - `bad_seed_is_error`           A missing, negative, fractional, non-numeric or too large seed
//!                                 is an error, never silently replaced by a default.
//! - `help_and_version_flags`      `--help` / `-h` show help and `--version` / `-V` the version,
//!                                 even after other flags.
//! - `unknown_arg_is_error`        Unknown flags (including lowercase `-w`) and stray arguments are
//!                                 errors.
//! - `clap_definition_is_valid`    The option definitions pass clap's own checks (e.g. no two
//!                                 options share a short flag).

use clap::Parser;

#[derive(Parser, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[command(name = "soulband", version)]
pub struct Options {
    /// Wizard mode
    #[arg(short = 'W', long)]
    pub wizard: bool,

    /// Start from seed N (a whole number from 0 to U64_MAX)
    #[arg(short, long, value_name = "N")]
    pub seed: Option<u64>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::error::ErrorKind;
    use clap::CommandFactory;

    /// Parses string literals as if they were command-line arguments
    ///
    /// * `args` (`&[&str]`) - The arguments, not including the program name
    fn parse_strs(args: &[&str]) -> Result<Options, clap::Error> {
        // clap expects the program name first, like `std::env::args()`.
        Options::try_parse_from(std::iter::once("soulband").chain(args.iter().copied()))
    }

    /// Returns the kind of error parsing `args` gives
    ///
    /// * `args` (`&[&str]`) - The arguments, not including the program name
    ///
    /// # Panics
    ///
    /// Panics if `args` parse successfully.
    fn error_kind(args: &[&str]) -> ErrorKind {
        parse_strs(args)
            .expect_err(&format!("{args:?} should not parse"))
            .kind()
    }

    #[test]
    fn no_args_gives_defaults() {
        let expected = Options {
            wizard: false,
            seed: None,
        };
        assert_eq!(Options::default(), expected);
        assert_eq!(parse_strs(&[]).unwrap(), expected);
    }

    #[test]
    fn wizard_flag_long_and_short() {
        let wizard = Options {
            wizard: true,
            ..Options::default()
        };
        assert_eq!(parse_strs(&["--wizard"]).unwrap(), wizard);
        assert_eq!(parse_strs(&["-W"]).unwrap(), wizard);
    }

    #[test]
    fn seed_flag_long_and_short() {
        let seeded = |wizard, seed| Options {
            wizard,
            seed: Some(seed),
        };
        assert_eq!(parse_strs(&["--seed", "42"]).unwrap(), seeded(false, 42));
        assert_eq!(parse_strs(&["--seed=42"]).unwrap(), seeded(false, 42));
        assert_eq!(parse_strs(&["-s", "0"]).unwrap(), seeded(false, 0));
        assert_eq!(parse_strs(&["-s7"]).unwrap(), seeded(false, 7));
        assert_eq!(
            parse_strs(&["-s", "18446744073709551615"]).unwrap(),
            seeded(false, u64::MAX)
        );
        assert_eq!(parse_strs(&["-W", "-s", "7"]).unwrap(), seeded(true, 7));
        assert_eq!(
            parse_strs(&["-s", "7", "--wizard"]).unwrap(),
            seeded(true, 7)
        );
    }

    #[test]
    fn bad_seed_is_error() {
        assert_eq!(error_kind(&["--seed"]), ErrorKind::InvalidValue);
        assert_eq!(error_kind(&["-s"]), ErrorKind::InvalidValue);
        for bad in ["abc", "1.5", "18446744073709551616", ""] {
            assert_eq!(
                error_kind(&["-s", bad]),
                ErrorKind::ValueValidation,
                "{bad:?}"
            );
        }
        // `-1` looks like a flag to clap, so it's reported as unknown rather than as a bad value.
        assert!(parse_strs(&["-s", "-1"]).is_err());
    }

    #[test]
    fn help_and_version_flags() {
        assert_eq!(error_kind(&["--help"]), ErrorKind::DisplayHelp);
        assert_eq!(error_kind(&["-h"]), ErrorKind::DisplayHelp);
        assert_eq!(error_kind(&["--wizard", "-h"]), ErrorKind::DisplayHelp);
        assert_eq!(error_kind(&["--version"]), ErrorKind::DisplayVersion);
        assert_eq!(error_kind(&["-V"]), ErrorKind::DisplayVersion);
    }

    #[test]
    fn unknown_arg_is_error() {
        assert_eq!(error_kind(&["--wizzard"]), ErrorKind::UnknownArgument);
        assert_eq!(error_kind(&["-w"]), ErrorKind::UnknownArgument);
        assert_eq!(
            error_kind(&["--wizard", "extra"]),
            ErrorKind::UnknownArgument
        );
    }

    /// The option definitions pass clap's own checks (e.g. no two options share a short flag)
    #[test]
    fn clap_definition_is_valid() {
        Options::command().debug_assert();
    }
}
