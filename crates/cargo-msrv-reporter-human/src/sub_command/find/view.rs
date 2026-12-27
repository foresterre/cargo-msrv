use crate::draw_target::term_width;
use crate::view::Human;
use cargo_msrv_reporter::event::FindResult;
use cargo_msrv_table::{Margin, Style, Table, Width};
use owo_colors::OwoColorize;
use std::fmt::{self, Display, Formatter};

impl Display for Human<'_, FindResult> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let result = self.0;
        let title = match result.package() {
            Some(package) => format!("Result for '{}':", package.name),
            None => "Result:".to_string(),
        };

        write!(f, "\n{}\n{}\n", title.bold(), result_table(result))
    }
}

fn result_table(result: &FindResult) -> String {
    fn msrv(result: &FindResult) -> String {
        result
            .msrv()
            .map(|version| format!("{}", version.green().bold().underline()))
            .unwrap_or_else(|| format!("{}", "N/A".red()))
    }

    let target = result.target.as_str();
    let search_method: &str = result.search_method.into();

    let content = [
        [
            format!("Considered ({} … {}):", "min".cyan(), "max".yellow()),
            format!(
                "Rust {} … Rust {}",
                result.minimum_version.cyan(),
                result.maximum_version.yellow()
            ),
        ],
        [
            "Search method:".to_string(),
            format!("{}", search_method.bright_purple()),
        ],
        ["MSRV:".to_string(), msrv(result)],
    ];

    let mut table = Table::new(Style::Blank, Width::AtMost(term_width()));
    table.rows(content).margin(Margin::new(2, 0, 1));
    if let Some(declared_msrv) = result.declared_msrv() {
        table.row(["Declared MSRV:".to_string(), declared_msrv.to_string()]);
    }
    table.row([
        format!("{}", "Target:".dimmed()),
        format!("{}", target.dimmed()),
    ]);

    table.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use cargo_msrv_context::context::SearchMethod;
    use msrv::MSRV;

    #[test]
    fn declared_msrv_is_separate_from_the_found_version() {
        let result = FindResult::new_msrv(
            MSRV::new("1.56.0".parse().unwrap()),
            "x",
            "1.56.0".parse().unwrap(),
            "1.60.0".parse().unwrap(),
            SearchMethod::Linear,
        );
        assert!(!result_table(&result).contains("Declared MSRV:"));

        let result = result.with_declared_msrv(Some(MSRV::new("1.60.0".parse().unwrap())));
        let output = result_table(&result);
        assert!(
            output
                .lines()
                .any(|line| { line.trim_start().starts_with("MSRV:") && line.contains("1.56.0") })
        );
        assert!(output.lines().any(|line| {
            line.trim_start().starts_with("Declared MSRV:") && line.contains("1.60.0")
        }));
    }
}
