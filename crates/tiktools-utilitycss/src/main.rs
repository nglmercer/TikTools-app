//! Command-line wrapper around the embedded Rust utility CSS compiler.

#![forbid(unsafe_code)]

use std::{fs, path::PathBuf, process::ExitCode};

use tiktools_utilitycss::compile_inputs_with_stylesheets_and_excludes;

const USAGE: &str = "usage: tiktools-utilitycss --output <file> [--stylesheet <file>] [--post-stylesheet <file>]... [--exclude <path>]... [--check] <input>...\n\nInputs may be source files or directories. Supported extensions: html, js, jsx, ts, tsx, vue, svelte.";

type CliArgs = (
    PathBuf,
    Option<PathBuf>,
    Vec<PathBuf>,
    Vec<PathBuf>,
    bool,
    Vec<PathBuf>,
);

fn parse_args() -> Result<CliArgs, String> {
    let mut output = None;
    let mut stylesheet = None;
    let mut post_stylesheets = Vec::new();
    let mut excludes = Vec::new();
    let mut check = false;
    let mut inputs = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--output" => {
                output = Some(PathBuf::from(
                    args.next().ok_or("--output requires a file")?,
                ));
            }
            "--stylesheet" => {
                stylesheet = Some(PathBuf::from(
                    args.next().ok_or("--stylesheet requires a file")?,
                ));
            }
            "--post-stylesheet" => {
                post_stylesheets.push(PathBuf::from(
                    args.next().ok_or("--post-stylesheet requires a file")?,
                ));
            }
            "--exclude" => {
                excludes.push(PathBuf::from(
                    args.next().ok_or("--exclude requires a path")?,
                ));
            }
            "--check" => check = true,
            "--help" | "-h" => return Err(USAGE.to_owned()),
            _ if arg.starts_with('-') => return Err(format!("unknown option {arg}\n{USAGE}")),
            _ => inputs.push(PathBuf::from(arg)),
        }
    }
    let output = output.ok_or_else(|| format!("missing --output\n{USAGE}"))?;
    if inputs.is_empty() {
        return Err(format!("missing input paths\n{USAGE}"));
    }
    Ok((
        output,
        stylesheet,
        post_stylesheets,
        excludes,
        check,
        inputs,
    ))
}

fn run() -> Result<(), String> {
    let (output, stylesheet, post_stylesheets, excludes, check, inputs) = parse_args()?;
    let build = compile_inputs_with_stylesheets_and_excludes(
        &inputs,
        stylesheet.as_deref(),
        &post_stylesheets,
        &excludes,
    )
    .map_err(|error| error.to_string())?;
    for diagnostic in &build.diagnostics {
        eprintln!("utilitycss warning: {}", diagnostic.text);
    }
    if check {
        let current = fs::read_to_string(&output).map_err(|error| {
            format!(
                "cannot read {}: {error}; run the utility-css generation task",
                output.display()
            )
        })?;
        if current != build.css {
            return Err(format!(
                "{} is stale; run the utility-css generation task",
                output.display()
            ));
        }
    } else {
        if let Some(parent) = output.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
        }
        fs::write(&output, &build.css)
            .map_err(|error| format!("cannot write {}: {error}", output.display()))?;
    }
    println!(
        "utilitycss: {} source(s), {} candidate(s), {} rule(s) -> {}",
        build.sources,
        build.candidates,
        build.rules,
        output.display()
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
