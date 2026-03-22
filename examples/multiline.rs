use ariadne::{Color, ColorGenerator, Config, Fmt, Label, Report, ReportKind, Source, Styleable};

fn main() {
    let mut colors = ColorGenerator::new();

    Report::build(ReportKind::Error, ("sample.tao", 32..33))
        .with_message("Incompatible types".to_string())
        .with_label(
            Label::new(("sample.tao", 32..33))
                .with_message(format!("This is of type {}", "Nat".style("a")))
                .with_style("a"),
        )
        .with_label(
            Label::new(("sample.tao", 52..55))
                .with_message(format!("This is of type {}", "Str".style("b")))
                .with_style("b"),
        )
        .with_label(
            Label::new(("sample.tao", 11..58))
                .with_message(format!(
                    "The values are outputs of this {} expression",
                    "match".style("out"),
                ))
                .with_style("out"),
        )
        .with_label(
            Label::new(("sample.tao", 0..58))
                .with_message(format!("The {} has a problem", "definition".style("out2"),))
                .with_style("out2"),
        )
        .with_label(
            Label::new(("sample.tao", 60..86))
                .with_message(format!("Usage of {} here", "definition".style("out2"),))
                .with_style("out2"),
        )
        .with_note(format!(
            "Outputs of {} expressions must coerce to the same type",
            "match".style("out")
        ))
        .with_config(
            Config::default()
                .with_style("a", colors.next().into())
                .with_style("b", colors.next().into())
                .with_style("out", Color::Blue.into())
                .with_style("out2", colors.next().into()),
        )
        .finish()
        .print(("sample.tao", Source::from(include_str!("sample.tao"))))
        .unwrap();
}
