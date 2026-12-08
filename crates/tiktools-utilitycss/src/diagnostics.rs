//! Compiler diagnostics and the error shared by every entry point.

use std::fmt;

use utilitycss_diagnostics::Severity;

/// One formatted compiler diagnostic, already source-qualified when possible.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UtilityDiagnostic {
    pub severity: Severity,
    pub text: String,
}

/// Compiler output plus formatted non-fatal diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UtilityBuild {
    pub css: String,
    pub diagnostics: Vec<UtilityDiagnostic>,
    pub sources: usize,
    pub candidates: usize,
    pub rules: usize,
}

/// Error returned by source discovery, IO, or compiler input validation.
#[derive(Debug)]
pub struct UtilityCssError(String);

impl fmt::Display for UtilityCssError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for UtilityCssError {}

pub(crate) fn error(message: impl Into<String>) -> UtilityCssError {
    UtilityCssError(message.into())
}

fn severity_name(severity: Severity) -> &'static str {
    match severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
        Severity::Note => "note",
        Severity::Help => "help",
    }
}

fn format_diagnostic(diagnostic: &utilitycss_diagnostics::Diagnostic) -> String {
    let location = match (diagnostic.source(), diagnostic.span()) {
        (Some(source), Some(span)) => {
            format!("{}:{}-{}", source.as_str(), span.start(), span.end())
        }
        (Some(source), None) => source.as_str().to_owned(),
        (None, Some(span)) => format!("{}-{}", span.start(), span.end()),
        (None, None) => String::new(),
    };
    format!(
        "{}{}: {} [{}]",
        if location.is_empty() {
            String::new()
        } else {
            format!("{location}: ")
        },
        severity_name(diagnostic.severity()),
        diagnostic.message(),
        diagnostic.code().as_str(),
    )
}

pub(crate) fn collect_diagnostics<'a>(
    compiler_diagnostics: impl IntoIterator<Item = &'a utilitycss_diagnostics::Diagnostic>,
    diagnostics: &mut Vec<UtilityDiagnostic>,
    errors: &mut Vec<String>,
) {
    for diagnostic in compiler_diagnostics {
        let text = format_diagnostic(diagnostic);
        if diagnostic.severity() == Severity::Error {
            errors.push(text.clone());
        }
        diagnostics.push(UtilityDiagnostic {
            severity: diagnostic.severity(),
            text,
        });
    }
}
