use crate::Tooltip;
use crate::prelude::*;
use crate::utils::format_number_with_commas;

#[derive(IntoElement, RegisterComponent)]
pub struct DiffStat {
    id: ElementId,
    added: usize,
    removed: usize,
    label_size: LabelSize,
    tooltip: Option<SharedString>,
    hide_zero_counts: bool,
}

impl DiffStat {
    pub fn new(id: impl Into<ElementId>, added: usize, removed: usize) -> Self {
        Self {
            id: id.into(),
            added,
            removed,
            label_size: LabelSize::Small,
            tooltip: None,
            hide_zero_counts: false,
        }
    }

    pub fn label_size(mut self, label_size: LabelSize) -> Self {
        self.label_size = label_size;
        self
    }

    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    pub fn hide_zero_counts(mut self, hide_zero_counts: bool) -> Self {
        self.hide_zero_counts = hide_zero_counts;
        self
    }

    pub fn total_changes(&self) -> usize {
        self.added.saturating_add(self.removed)
    }

    fn show_added(&self) -> bool {
        !self.hide_zero_counts || self.added > 0 || self.removed == 0
    }

    fn show_removed(&self) -> bool {
        !self.hide_zero_counts || self.removed > 0 || self.added == 0
    }
}

impl RenderOnce for DiffStat {
    fn render(self, _: &mut Window, _cx: &mut App) -> impl IntoElement {
        let show_added = self.show_added();
        let show_removed = self.show_removed();
        let tooltip = self.tooltip;
        let label_size = self.label_size;
        let added = format_number_with_commas(self.added as u128);
        let removed = format_number_with_commas(self.removed as u128);

        h_flex()
            .id(self.id)
            .gap_1()
            .when(show_added, |this| {
                this.child(
                    Label::new(format!("+\u{2009}{added}"))
                        .color(Color::VersionControlAdded)
                        .size(label_size),
                )
            })
            .when(show_removed, |this| {
                this.child(
                    Label::new(format!("\u{2012}\u{2009}{removed}"))
                        .color(Color::VersionControlDeleted)
                        .size(label_size),
                )
            })
            .when_some(tooltip, |this, tooltip| {
                this.tooltip(Tooltip::text(tooltip))
            })
    }
}

impl Component for DiffStat {
    fn scope() -> ComponentScope {
        ComponentScope::VersionControl
    }

    fn description() -> &'static str {
        "A compact summary of additions and deletions for a diff, \
        displayed as colored insertion and deletion counts."
    }

    fn preview(_window: &mut Window, cx: &mut App) -> AnyElement {
        let container = || {
            h_flex()
                .py_4()
                .w_72()
                .justify_center()
                .border_1()
                .border_color(cx.theme().colors().border_variant)
                .bg(cx.theme().colors().panel_background)
        };

        let diff_stat_example = vec![
            single_example(
                "Default",
                container()
                    .child(DiffStat::new("id", 1_234, 5_678))
                    .into_any_element(),
            ),
            single_example(
                "Additions Only (Hide Zeros)",
                container()
                    .child(DiffStat::new("additions-only", 42, 0).hide_zero_counts(true))
                    .into_any_element(),
            ),
            single_example(
                "Deletions Only (Hide Zeros)",
                container()
                    .child(DiffStat::new("deletions-only", 0, 17).hide_zero_counts(true))
                    .into_any_element(),
            ),
        ];

        example_group(diff_stat_example).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_shows_both_counts() {
        let stat = DiffStat::new("default", 10, 0);
        assert!(stat.show_added());
        assert!(stat.show_removed());
    }

    #[test]
    fn test_hide_zero_counts_omits_zero_side() {
        let additions_only = DiffStat::new("add-only", 12, 0).hide_zero_counts(true);
        assert!(additions_only.show_added());
        assert!(!additions_only.show_removed());

        let deletions_only = DiffStat::new("del-only", 0, 8).hide_zero_counts(true);
        assert!(!deletions_only.show_added());
        assert!(deletions_only.show_removed());

        let both_non_zero = DiffStat::new("both", 3, 5).hide_zero_counts(true);
        assert!(both_non_zero.show_added());
        assert!(both_non_zero.show_removed());
    }

    #[test]
    fn test_hide_zero_counts_keeps_both_when_diff_is_empty() {
        let empty = DiffStat::new("empty", 0, 0).hide_zero_counts(true);
        assert!(empty.show_added());
        assert!(empty.show_removed());
    }

    #[test]
    fn test_total_changes_saturates() {
        assert_eq!(DiffStat::new("normal", 15, 27).total_changes(), 42);
        assert_eq!(DiffStat::new("max", usize::MAX, 10).total_changes(), usize::MAX);
    }
}
