use anyhow::Context;
use ariadne::{ColorGenerator, Label, Report, ReportKind, Source};
use core::{
    str::FromStr,
    sync::atomic::{AtomicBool, Ordering::Relaxed},
};
use dice::{
    Formatter,
    expr::{Die, Expression, Number},
};
use std::{io::IsTerminal, rc::Rc};
#[cfg(all(target_env = "musl", target_pointer_width = "64"))]
#[global_allocator]
static ALLOC: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

fn print_parse_error<'a>(errors: &dice::ParseError<'a>, expr: &'a str) -> anyhow::Result<()> {
    let mut colours = ColorGenerator::new();
    let mut report =
        Report::build(ReportKind::Error, ("input", 0..expr.len())).with_message("Unable to parse dice expression");
    for e in errors {
        report.add_label(
            Label::new(("input", e.span().into_range())).with_color(colours.next()).with_message(e.reason()),
        );
    }
    Ok(report.finish().eprint(("input", Source::from(expr)))?)
}

trait IteratorExt: Iterator<Item = String> {
    fn join(&mut self, sep: &str) -> String {
        use core::fmt::Write;
        self.next().map_or_else(String::new, |first| {
            let (cap, _) = self.size_hint();
            let mut ret = String::with_capacity(sep.len() * cap);
            write!(&mut ret, "{first}").unwrap();
            self.for_each(|v| {
                write!(&mut ret, "{sep}{v}").unwrap();
            });
            ret
        })
    }
}

impl<I: Iterator<Item = String>> IteratorExt for I {}

#[derive(Debug)]
struct AnsiFormatter {
    in_dropped: AtomicBool,
}

impl AnsiFormatter {
    #[must_use]
    pub const fn new() -> Self {
        Self { in_dropped: AtomicBool::new(false) }
    }
}

impl Formatter for AnsiFormatter {
    fn format(&self, node: &Number) -> String {
        self.in_dropped.store(false, Relaxed);
        self.format_number(node)
    }

    fn format_number(&self, node: &Number) -> String {
        if !node.kept() && !self.in_dropped.load(Relaxed) {
            self.in_dropped.store(true, Relaxed);
            let inner = self.format_generic(node);
            self.in_dropped.store(false, Relaxed);
            format!("\x1b[31m{inner}\x1b[0m")
        } else {
            self.format_generic(node)
        }
    }

    fn format_expression(&self, expr: &Expression) -> String {
        format!("{} = \x1b[1m{}\x1b[0m", self.format_number(expr.roll()), expr.roll().total())
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn format_die(&self, die: &Die) -> String {
        die.values()
            .iter()
            .map(|v| {
                let mut inner = self.format_number(v);
                if v.number() as u32 == 1 || die.sides() == v.number() as u32 {
                    inner = format!("\x1b[4m{inner}\x1b[0m");
                }
                inner
            })
            .join(", ")
    }
}

fn command() -> clap::Command {
    const USAGE: &str = "{name} {version}{author-section}{about-section}\n{usage-heading} {usage}\n\n{all-args}";
    let v = env!("CARGO_PKG_VERSION");
    let version = match (v.find('-'), env!("DICE_BUILD_GIT_HASH")) {
        (Some(_), hash) if !hash.is_empty() => {
            concat!(env!("CARGO_PKG_VERSION"), " (rev: ", env!("DICE_BUILD_GIT_HASH"), ")")
        }
        _ => v,
    };
    clap::Command::new(env!("CARGO_BIN_NAME"))
        .name("d20")
        .author("Isis E. <isis@5ht2.me>")
        .help_template(USAGE)
        .about("messing around with dice")
        .arg(
            clap::Arg::new("allow_comments")
                .action(clap::ArgAction::SetTrue)
                .short('C')
                .long("allow-comments")
                .help("allow comments in the expression"),
        )
        .arg(
            clap::Arg::new("adv")
                .action(clap::ArgAction::SetTrue)
                .short('a')
                .long("advantage")
                .alias("adv")
                .help("roll with advantage")
                .conflicts_with("dis"),
        )
        .arg(
            clap::Arg::new("dis")
                .action(clap::ArgAction::SetTrue)
                .short('d')
                .long("disadvantage")
                .alias("dis")
                .help("roll with disadvantage")
                .conflicts_with("adv"),
        )
        .arg(
            clap::Arg::new("expr")
                .required(false)
                .default_value("d20")
                .help("the dice expression")
                .value_name("EXPRESSION"),
        )
        .group(clap::ArgGroup::new("roll").args(["adv", "dis", "expr", "allow_comments"]).multiple(true))
        .arg(
            clap::Arg::new("repl")
                .short('r')
                .long("repl")
                .help("start a REPL")
                .action(clap::ArgAction::SetTrue)
                .conflicts_with("roll"),
        )
        .arg(
            clap::Arg::new("config")
                .short('c')
                .long("config")
                .value_name("FILE")
                .help("the config file to use")
                .required(false)
                .value_parser(clap::value_parser!(std::path::PathBuf)),
        )
        .version(version)
}

fn system(cmdstr: &str) -> Result<std::process::ExitStatus, std::io::Error> {
    #[cfg(windows)]
    const SHELL: (&str, &str) = ("cmd.exe", "/c");
    #[cfg(not(windows))]
    const SHELL: (&str, &str) = ("sh", "-c");
    std::process::Command::new(SHELL.0).arg(SHELL.1).arg(cmdstr).spawn().and_then(|mut child| child.wait())
}

fn main() -> std::process::ExitCode {
    go().unwrap_or_else(|e| {
        eprintln!("Error: {e}");
        for e in e.chain().skip(1) {
            eprintln!("Caused by: {e}");
        }
        std::process::ExitCode::FAILURE
    })
}

fn roll_one<F: Formatter + Clone>(
    roller: &dice::Roller<dice::ExpressionContext, F>,
    expr: &str,
    adv: dice::Advantage,
    allow_comments: bool,
) -> anyhow::Result<Option<dice::RollResult<F>>> {
    let tree = match roller.parse(expr, allow_comments) {
        Ok(tree) => tree,
        Err(e) => {
            print_parse_error(&e, expr)?;
            return Ok(None);
        }
    };
    Ok(roller.roll_expr(tree, adv, &mut roller.default_rng()).map(Some)?)
}

fn go() -> anyhow::Result<std::process::ExitCode> {
    let args = command().get_matches();
    let roller = dice::Roller::builder();
    let provided_path = args.get_one::<std::path::PathBuf>("config");
    let file = provided_path
        .cloned()
        .or_else(|| libplatform::config_dir().map(|p| p.join("config.toml")).filter(|p| p.exists()));
    let config = if let Some(ref file) = file {
        let contents = std::fs::read_to_string(file)
            .with_context(|| format!("Failed to read config file at {}", file.display()))?;
        Some(libconfig::Config::from_str(&contents).context("failed to parse config file")?)
    } else {
        None
    };
    if args.get_flag("repl") {
        Ok(repl(
            roller.formatter(Rc::new(AnsiFormatter::new())).allow_comments(true).build(),
            config.as_ref().map(libconfig::Config::to_replacer).transpose()?,
        )
        .map(|_| std::process::ExitCode::SUCCESS)?)
    } else {
        let allow_comments = args.get_flag("allow_comments");
        let adv = if args.get_flag("adv") {
            dice::Advantage::Advantage
        } else if args.get_flag("dis") {
            dice::Advantage::Disadvantage
        } else {
            dice::Advantage::None
        };
        let expr = args.get_one::<String>("expr").unwrap().to_owned();
        let expr = if let Some(config) = &config { config.to_replacer()?.replace(&expr) } else { expr };
        if std::io::stdout().is_terminal() {
            let roller = roller.formatter(Rc::new(AnsiFormatter::new())).build();
            let Some(res) = roll_one(&roller, &expr, adv, allow_comments)? else {
                return Ok(std::process::ExitCode::FAILURE);
            };
            println!("{res}");
        } else {
            let roller = roller.formatter(Rc::new(dice::MarkdownFormatter::new())).build();
            let Some(res) = roll_one(&roller, &expr, adv, allow_comments)? else {
                return Ok(std::process::ExitCode::FAILURE);
            };
            println!("{res}");
        }
        Ok(std::process::ExitCode::SUCCESS)
    }
}

const fn break_char(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '>' | '<' | '=' | '(' | ',' | '+' | '-' | '*' | '/' | '%')
}

fn word(line: &str, pos: usize) -> (usize, &str) {
    let line = &line[..pos];
    if line.is_empty() {
        return (0, line);
    }
    let mut start = None;
    for (i, c) in line.char_indices().rev() {
        if break_char(c) {
            start = Some(i + c.len_utf8());
            break;
        }
    }
    match start {
        Some(start) => (start, &line[start..]),
        None => (0, line),
    }
}

struct Completions<'a> {
    possibles: &'a [String],
}

impl Completions<'_> {
    fn generate(&self, partial: &str) -> Vec<rustyline::completion::Pair> {
        let mut entries = vec![];
        for possible in self.possibles {
            if possible.len() >= partial.len() && possible[..partial.len()].eq_ignore_ascii_case(partial) {
                entries.push(rustyline::completion::Pair { display: possible.clone(), replacement: possible.clone() });
            }
        }
        entries
    }
}

impl rustyline::completion::Completer for Completions<'_> {
    type Candidate = rustyline::completion::Pair;

    fn complete(
        &self,
        line: &str,
        pos: usize,
        _ctx: &rustyline::Context<'_>,
    ) -> rustyline::Result<(usize, Vec<Self::Candidate>)> {
        let (start, partial) = word(line, pos);
        let matches = self.generate(partial);
        Ok((start, matches))
    }
}

impl rustyline::validate::Validator for Completions<'_> {}
impl rustyline::highlight::Highlighter for Completions<'_> {}
impl rustyline::hint::Hinter for Completions<'_> {
    type Hint = String;
}
impl rustyline::Helper for Completions<'_> {}

fn repl(
    roller: dice::Roller<dice::ExpressionContext, Rc<AnsiFormatter>>,
    replacer: Option<libconfig::Replacer>,
) -> rustyline::Result<()> {
    let history_file = libplatform::config_dir().filter(|p| p.exists()).map(|p| p.join(".dice_history"));
    let adv_searcher = aho_corasick::AhoCorasick::new(["adv", "dis"]).expect("aho-corasick failed");
    let mut rl = rustyline::Editor::<Completions, _>::new()?;
    let possibles = if let Some(ref replacer) = replacer { replacer.keys() } else { &[] };
    rl.set_helper(Some(Completions { possibles }));
    if let Some(history_file) = history_file.as_deref().filter(|p| p.exists()) {
        rl.load_history(&history_file)?;
    }
    println!("Welcome to the dice REPL. Enter any dice expression to roll it.");
    loop {
        let readline = rl.readline("dice> ");
        match readline {
            Ok(mut expr) => {
                if expr.trim().is_empty() {
                    expr = "1d20".to_string()
                } else {
                    rl.add_history_entry(expr.as_str())?;
                    if let Some(ref history_file) = history_file {
                        rl.save_history(&history_file)?;
                    }
                    if expr.trim().eq_ignore_ascii_case("quit") || expr.trim().eq_ignore_ascii_case("exit") {
                        break;
                    }
                    if let Some(cmd) = expr.strip_prefix('!') {
                        let code = system(cmd.trim())?;
                        if !code.success() {
                            eprintln!("\nCommand exited with {code}");
                        }
                        continue;
                    }
                }
                let expr = if let Some(ref replacer) = replacer { replacer.replace(&expr) } else { expr };
                let adv = if let Some(m) = adv_searcher.find(&expr) {
                    if m.pattern() == aho_corasick::PatternID::must(0) {
                        dice::Advantage::Advantage
                    } else {
                        dice::Advantage::Disadvantage
                    }
                } else {
                    dice::Advantage::None
                };
                let tree = match roller.parse(&expr, true) {
                    Ok(tree) => tree,
                    Err(e) => {
                        let _ = print_parse_error(&e, &expr);
                        continue;
                    }
                };
                let roll = roller
                    .roll_expr(tree, adv, &mut roller.default_rng())
                    .map_or_else(|e| e.to_string(), |r| r.to_string());
                println!("{roll}");
            }
            Err(rustyline::error::ReadlineError::Interrupted) => std::process::exit(1),
            Err(rustyline::error::ReadlineError::Eof) => {
                break;
            }
            Err(e) => return Err(e),
        }
    }
    Ok(())
}
