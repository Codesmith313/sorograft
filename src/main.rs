use std::path::PathBuf;
use std::process::ExitCode;

use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use sorograft::compare::{compare, Severity};
use sorograft::report::{self, Verdict};
use sorograft::spec;

/// Catch breaking Soroban contract upgrades before they ship.
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Compare the deployed build with the new one and report what breaks
    Check {
        /// The wasm that is deployed today (`-` reads standard input)
        old: PathBuf,
        /// The wasm you are about to upgrade to (`-` reads standard input)
        new: PathBuf,
        /// Output format
        #[arg(short, long, value_enum, default_value_t = Format::Text)]
        format: Format,
        /// Also fail (exit 1) on warnings, not only on breaking changes
        #[arg(long)]
        deny_warnings: bool,
        /// Show info findings (additions) in the text output too
        #[arg(long)]
        all: bool,
    },
    /// Print the interface sorograft reads from a wasm: functions, types,
    /// errors and events
    Inspect {
        wasm: PathBuf,
        /// Output format (text or json)
        #[arg(short, long, value_enum, default_value_t = Format::Text)]
        format: Format,
    },
    /// Print a shell completion script, e.g.
    /// `sorograft completions zsh > ~/.zfunc/_sorograft`
    Completions {
        #[arg(value_enum)]
        shell: Shell,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Shell {
    Bash,
    Zsh,
    Fish,
    Powershell,
    Elvish,
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Text,
    Markdown,
    Json,
}

/// Exit codes: 0 safe, 1 breaking (or warnings with --deny-warnings),
/// 2 bad input. Documented in docs/exit-codes.md.
fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode, spec::SpecError> {
    match cli.command {
        Command::Check {
            old,
            new,
            format,
            deny_warnings,
            all,
        } => {
            if spec::is_stdin(&old) && spec::is_stdin(&new) {
                eprintln!("error: only one of old and new can be read from standard input (-)");
                return Ok(ExitCode::from(2));
            }
            let (old_iface, new_iface) = match (spec::load(&old), spec::load(&new)) {
                (Ok(o), Ok(n)) => (o, n),
                (Err(e), Ok(_)) | (Ok(_), Err(e)) => return Err(e),
                (Err(a), Err(b)) => {
                    eprintln!("error: {a}");
                    return Err(b);
                }
            };
            // Comparing a build with itself is almost always a CI mistake.
            let either_stdin = spec::is_stdin(&old) || spec::is_stdin(&new);
            if !either_stdin && std::fs::read(&old).ok() == std::fs::read(&new).ok() {
                eprintln!(
                    "warning: old and new are identical: {} and {}",
                    old.display(),
                    new.display()
                );
            }
            let findings = compare(&old_iface, &new_iface);
            match format {
                Format::Text => print!(
                    "{}\n{}",
                    report::sdk_line(&old_iface, &new_iface),
                    report::text_styled(&findings, all, use_color())
                ),
                Format::Markdown => print!(
                    "{}",
                    report::markdown_with_builds(&findings, &old_iface, &new_iface)
                ),
                Format::Json => println!("{}", report::json(&findings)),
            }
            let fail = match Verdict::of(&findings) {
                Verdict::Breaking => true,
                Verdict::NeedsAttention => deny_warnings,
                Verdict::Compatible => false,
            };
            debug_assert!(!fail || findings.iter().any(|f| f.severity >= Severity::Warning));
            Ok(if fail {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            })
        }
        Command::Completions { shell } => {
            use clap_complete::{generate, shells};
            let mut cmd = Cli::command();
            let out = &mut std::io::stdout();
            match shell {
                Shell::Bash => generate(shells::Bash, &mut cmd, "sorograft", out),
                Shell::Zsh => generate(shells::Zsh, &mut cmd, "sorograft", out),
                Shell::Fish => generate(shells::Fish, &mut cmd, "sorograft", out),
                Shell::Powershell => generate(shells::PowerShell, &mut cmd, "sorograft", out),
                Shell::Elvish => generate(shells::Elvish, &mut cmd, "sorograft", out),
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Inspect { wasm, format } => {
            let iface = spec::load(&wasm)?;
            match format {
                Format::Json => println!(
                    "{}",
                    serde_json::to_string_pretty(&iface).expect("interface serialises")
                ),
                _ => print!("{}", inspect_text(&iface)),
            }
            Ok(ExitCode::SUCCESS)
        }
    }
}

/// Colour only for a terminal, and never when `NO_COLOR` is set to
/// anything non-empty (<https://no-color.org>).
fn use_color() -> bool {
    use std::io::IsTerminal;
    std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty())
}

fn inspect_text(i: &sorograft::model::Interface) -> String {
    let mut out = format!(
        "built with soroban-sdk {}\n",
        i.sdk_version.as_deref().unwrap_or("(not recorded)")
    );
    let params = |ps: &[sorograft::model::Param]| {
        ps.iter()
            .map(|p| format!("{}: {}", p.name, p.ty))
            .collect::<Vec<_>>()
            .join(", ")
    };
    out.push_str(&format!("functions ({})\n", i.functions.len()));
    for (n, f) in &i.functions {
        out.push_str(&format!(
            "  {n}({}){}\n",
            params(&f.inputs),
            f.output
                .as_ref()
                .map(|o| format!(" -> {o}"))
                .unwrap_or_default()
        ));
    }
    if !i.structs.is_empty() {
        out.push_str(&format!("structs ({})\n", i.structs.len()));
        for (n, s) in &i.structs {
            out.push_str(&format!("  {n} {{ {} }}\n", params(&s.fields)));
        }
    }
    if !i.unions.is_empty() {
        out.push_str(&format!("enums with data ({})\n", i.unions.len()));
        for (n, u) in &i.unions {
            let cases: Vec<String> = u
                .cases
                .iter()
                .map(|(c, t)| {
                    if t.is_empty() {
                        c.clone()
                    } else {
                        format!("{c}({})", t.join(", "))
                    }
                })
                .collect();
            out.push_str(&format!("  {n} {{ {} }}\n", cases.join(", ")));
        }
    }
    for (title, map) in [("integer enums", &i.enums), ("errors", &i.errors)] {
        if !map.is_empty() {
            out.push_str(&format!("{title} ({})\n", map.len()));
            for (n, e) in map {
                let cases: Vec<String> =
                    e.cases.iter().map(|(c, v)| format!("{c} = {v}")).collect();
                out.push_str(&format!("  {n} {{ {} }}\n", cases.join(", ")));
            }
        }
    }
    if !i.events.is_empty() {
        out.push_str(&format!("events ({})\n", i.events.len()));
        for (n, e) in &i.events {
            out.push_str(&format!(
                "  {n} topics [{}{}] data {} ({})\n",
                e.prefix_topics.join(", "),
                if e.topics.is_empty() {
                    String::new()
                } else {
                    format!(", {}", params(&e.topics))
                },
                e.data_format,
                params(&e.data)
            ));
        }
    }
    out
}
