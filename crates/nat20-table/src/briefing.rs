//! What a wake tells its agent, written with the prompt pack's templates (CON-97, design
//! `docs/design/agents-on-device-design.md` §2). The loop puts together [`BriefingLine`]s, facts
//! with no sentence of their own; while the agents still run on the table, they are written here.

use std::sync::LazyLock;

use nat20_runtime::BriefingTemplates;
pub use nat20_seat_contract::BriefingLine;

/// The pack's briefing templates. The build holds them, so a sentence can't be missing at play.
static TEMPLATES: LazyLock<BriefingTemplates> = LazyLock::new(|| {
    BriefingTemplates::parse(include_str!("../../../prompts/briefing.md"))
        .expect("prompts/briefing.md reads")
});

/// The pack's briefing templates, for the runtime that writes them.
pub fn templates() -> &'static BriefingTemplates {
    &TEMPLATES
}

/// The briefing the model reads: each line's sentence, one under another.
pub fn render(lines: &[BriefingLine]) -> String {
    // A runtime test holds every kind of line against its template.
    TEMPLATES
        .render(lines)
        .expect("prompts/briefing.md has every line's sentence")
}

/// A line of data.
pub fn data(text: impl Into<String>) -> BriefingLine {
    BriefingLine::Text { text: text.into() }
}
