use clap::builder::{PossibleValuesParser, Styles};
use clap::error::ErrorKind;
use clap::{Args, CommandFactory as _, Parser, Subcommand};

#[derive(clap::ValueEnum, Debug, Clone, PartialEq, Eq)]
pub enum SortOrder {
    /// Most-frecent first (default).
    Descending,
    /// Least-frecent first.
    Ascending,
}

#[derive(Parser, Debug)]
#[command(
    name = "memy",
    version = option_env!("GIT_VERSION"),
    styles = Styles::styled(),
    author = "Andrew Ferrier",
    about = "Track and recall frequently and recently used files or directories.",
    subcommand_required = true,
    override_usage = r#"
  memy note <FILES...> - note some files
  memy list            - list noted files in frecency order"#)]
pub struct Cli {
    /// Enable verbose logging (repeat for more verbosity)
    #[arg(display_order = 100, short, long, global = true, action = clap::ArgAction::Count, default_value_t = 0)]
    pub verbose: u8,

    /// Override advanced configuration options normally set in memy.toml
    #[arg(display_order = 101, short, long, global = true, value_parser = parse_key_val, value_name("OPTION=VALUE"), number_of_values = 1)]
    pub config: Vec<(String, String)>,

    /// Output colorization
    #[arg(display_order = 102, long, global = true, default_value = "automatic", value_name = "WHEN", alias="colour", value_parser = PossibleValuesParser::new(["always", "automatic", "never"]))]
    pub color: String,

    #[command(subcommand)]
    pub command: Commands,
}

fn parse_key_val(key_value: &str) -> Result<(String, String), String> {
    let (key_str, value_str) = key_value
        .split_once('=')
        .ok_or_else(|| format!("Invalid key=value pair: missing '=' in '{key_value}'"))?;

    let key = key_str.trim().to_owned();
    let mut value = value_str.trim().to_owned();

    if let Some(stripped) = value.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
        value = stripped.to_owned();
    } else if let Some(stripped) = value.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')) {
        value = stripped.to_owned();
    }

    Ok((key, value))
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Note usage of (add to database) one or more paths
    Note(NoteArgs),
    /// List paths by frecency score
    #[command(visible_alias = "ls")]
    List(ListArgs),
    /// Show statistics about noted paths
    Stats(StatsArgs),
    /// Show contents of a memy hook
    Hook {
        #[arg(value_enum)]
        hook_name: Option<String>,
    },
    /// Generate a default memy.toml config file on stdout
    GenerateConfig {},
    /// Generate shell completion scripts
    Completions {
        /// The shell to generate completions for
        #[arg(value_enum)]
        shell: Option<clap_complete::Shell>,
    },
    /// Find most frecent directory/ies matching keywords (zoxide-compatible when used with shell hook aliases)
    #[command(hide = true)]
    Z(ZArgs),
    /// Open a file with the platform default application (e.g. xdg-open on Linux, open on macOS)
    #[command(hide = true)]
    Open(OpenArgs),
}

#[derive(Args, Debug)]
pub struct ZArgs {
    /// Show all matching directories interactively via an output filter (e.g. fzf)
    #[arg(short = 'i', long)]
    pub interactive: bool,

    /// Keywords to match against noted directories
    #[arg(value_name = "KEYWORDS", num_args = 0..)]
    pub keywords: Vec<String>,
}

#[derive(Args, Debug)]
pub struct NoteArgs {
    /// One or more paths to note
    #[arg(value_name = "PATHS")]
    pub paths: Vec<String>,
}

#[derive(Args, Debug)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "CLI flags are naturally boolean"
)]
pub struct ListArgs {
    /// Show only files in the list
    #[arg(short, long, conflicts_with = "directories_only")]
    pub files_only: bool,

    /// Show only directories in the list
    #[arg(short, long, conflicts_with = "files_only")]
    pub directories_only: bool,

    /// Output format
    #[arg(long, default_value = "plain", value_name = "FORMAT", value_parser = PossibleValuesParser::new(["plain", "csv", "json"]))]
    pub format: String,

    /// Only show paths noted after a specific time. Can use durations (e.g., '4d', '3h', '4d3h') or
    /// ISO-8601 date/timestamps (e.g., '2025-01-01', '2025-01-01T12:00:00')
    #[arg(long, value_name = "TIME")]
    pub newer_than: Option<String>,

    /// Return only the top N results (most or least frecent, depending on --sort)
    #[arg(long, value_name = "N")]
    pub limit_results: Option<usize>,

    #[arg(long, value_name = "N", hide = true)]
    pub head: Option<usize>,

    /// Sort order for the output
    #[arg(long, value_name = "ORDER")]
    pub sort: Option<SortOrder>,

    /// Show paths under the home directory using `~` prefixes
    #[arg(long)]
    pub pretty_paths: bool,

    /// Pipe output through a command, defaulting to an interactive filter like `fzf`
    #[arg(short = 's', long = "output-filter", alias = "select-filter")]
    pub output_filter: bool,

    /// Output filter command (overrides `MEMY_OUTPUT_FILTER` environment variable and `memy_output_filter` config)
    #[arg(
        long = "output-filter-command",
        alias = "select-filter-command",
        value_name = "OUTPUT_FILTER_COMMAND",
        requires = "output_filter"
    )]
    pub output_filter_command: Option<String>,

    /// Enable zoxide-compatible shortcut behaviours (home dir on no keywords, existing dir
    /// passthrough, '-' error); intended for use by shell hooks only
    #[arg(long, hide = true)]
    pub zoxide_compatible: bool,

    /// Search keywords (case-insensitive, must appear in path in the order provided, last keyword must appear in
    /// the last path component)
    #[arg(value_name = "KEYWORDS", num_args = 0..)]
    pub keywords: Vec<String>,
}

#[allow(dead_code, reason = "Code is used outside of build.rs")]
impl ListArgs {
    #[must_use]
    pub fn effective_limit_results(&self) -> Option<usize> {
        self.limit_results.or(self.head)
    }
}

#[derive(Args, Debug)]
pub struct OpenArgs {
    /// Path to the file to open
    #[arg(value_name = "PATH")]
    pub path: String,
}

#[derive(Args, Debug)]
pub struct StatsArgs {
    /// Output format
    #[arg(long, default_value = "plain", value_name = "FORMAT", value_parser = PossibleValuesParser::new(["plain", "json"]))]
    pub format: String,
}

#[must_use]
#[allow(dead_code, reason = "Code is used outside of build.rs")]
pub fn parse() -> Cli {
    let cli = Cli::parse();

    if let Commands::List(list_args) = &cli.command
        && list_args.output_filter
        && list_args.format != "plain"
    {
        Cli::command()
            .error(
                ErrorKind::ArgumentConflict,
                "--output-filter can only be used with --format plain",
            )
            .exit();
    }

    cli
}

/// Copy `cmd`, dropping subcommands marked hidden so generated completions omit them.
fn leak(value: &str) -> &'static str {
    Box::leak(value.to_owned().into_boxed_str())
}

pub fn command_without_hidden_subcommands(cmd: &clap::Command) -> clap::Command {
    let mut out = clap::Command::new(leak(cmd.get_name()));
    if let Some(bin) = cmd.get_bin_name() {
        out = out.bin_name(leak(bin));
    }
    if let Some(version) = cmd.get_version() {
        out = out.version(leak(version));
    }
    if let Some(about) = cmd.get_about() {
        out = out.about(about.clone());
    }
    for alias in cmd.get_visible_aliases() {
        out = out.visible_alias(leak(alias));
    }
    let visible: Vec<&str> = cmd.get_visible_aliases().collect();
    for alias in cmd.get_all_aliases() {
        if !visible.contains(&alias) {
            out = out.alias(leak(alias));
        }
    }
    for arg in cmd.get_arguments() {
        out = out.arg(arg.clone());
    }
    if cmd.is_subcommand_required_set() {
        out = out.subcommand_required(true);
    }
    for sub in cmd.get_subcommands() {
        if sub.is_hide_set() {
            continue;
        }
        out = out.subcommand(command_without_hidden_subcommands(sub));
    }
    out
}

#[allow(clippy::unwrap_used, reason = "unwrap() OK inside tests")]
#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn test_parse_key_val_no_equal_sign() {
        assert!(parse_key_val("invalidkeyvalue").is_err());
        assert_eq!(
            parse_key_val("invalidkeyvalue").unwrap_err(),
            "Invalid key=value pair: missing '=' in 'invalidkeyvalue'"
        );
    }

    #[test]
    fn test_parse_key_val_padded() {
        assert_eq!(
            parse_key_val(" a = b ").unwrap(),
            ("a".to_owned(), "b".to_owned())
        );
        assert_eq!(
            parse_key_val(" a = \"b \" ").unwrap(),
            ("a".to_owned(), "b ".to_owned())
        );
        assert_eq!(
            parse_key_val(" a = ' b' ").unwrap(),
            ("a".to_owned(), " b".to_owned())
        );
    }

    proptest! {
        #[test]
        fn proptest_parse_key_val(
            key_first in prop::sample::select(
                ('a'..='z').chain('A'..='Z').chain(core::iter::once('_')).collect::<Vec<_>>()
            ),
            key_rest in prop::collection::vec(
                prop::sample::select(
                    ('a'..='z')
                        .chain('A'..='Z')
                        .chain('0'..='9')
                        .chain(vec!['_','-'].into_iter())
                        .collect::<Vec<_>>()
                ),
                0..=10
            ),
            value_raw in prop::collection::vec(
                prop::sample::select(
                    ('a'..='z')
                        .chain('A'..='Z')
                        .chain('0'..='9')
                        .chain(vec![' ','_','-','.','='].into_iter())
                        .collect::<Vec<_>>()
                ),
                0..=20
            ),
            quote_type in prop_oneof![Just("\""), Just("'"), Just("none")],
            whitespace in prop::collection::vec(
                prop::sample::select(vec![' ', '\t']),
                0..=5
            )
        )
        {
            let value_raw_string: String = value_raw.into_iter().collect();
            let whitespace_string: String = whitespace.into_iter().collect();

            prop_assume!(
                !(value_raw_string.chars().any(char::is_whitespace) && quote_type == "none")
            );

            let input_value_str = match quote_type{
                "\"" => format!("\"{value_raw_string}\""),
                "'" => format!("'{value_raw_string}'"),
                "none" => value_raw_string.clone(),
                _ => String::new(),
            };

            let key: String = core::iter::once(key_first).chain(key_rest.into_iter()).collect();

            let input_str = format!("{whitespace_string}{key}{whitespace_string}={whitespace_string}{input_value_str}{whitespace_string}");

            let (parsed_key, parsed_value) = parse_key_val(&input_str).unwrap_or_else(|_| panic!("Parsing failed for input: \"{input_str}\""));

            assert_eq!(parsed_key, key, "Key mismatch for input: \"{input_str}\"");
            assert_eq!(parsed_value, value_raw_string, "Value mismatch for input: \"{input_str}\"");
        }
    }
}
