use gpui::FontWeight;

use crate::prelude::*;

const DEFAULT_MAX_COUNT: usize = 99;

/// A small, pill-shaped badge that displays a numeric count.
///
/// The count is capped at `max_count` (99 by default) and displayed with a "+"
/// suffix beyond that.
#[derive(IntoElement, RegisterComponent)]
pub struct CountBadge {
    count: usize,
    max_count: usize,
    hide_when_zero: bool,
}

impl CountBadge {
    pub fn new(count: usize) -> Self {
        Self {
            count,
            max_count: DEFAULT_MAX_COUNT,
            hide_when_zero: false,
        }
    }

    pub fn max_count(mut self, max_count: usize) -> Self {
        self.max_count = max_count;
        self
    }

    pub fn hide_when_zero(mut self, hide_when_zero: bool) -> Self {
        self.hide_when_zero = hide_when_zero;
        self
    }

    pub fn is_visible(&self) -> bool {
        !(self.hide_when_zero && self.count == 0)
    }

    pub fn formatted_label(&self) -> String {
        if self.count > self.max_count {
            format!("{}+", self.max_count)
        } else {
            self.count.to_string()
        }
    }
}

impl RenderOnce for CountBadge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        if !self.is_visible() {
            return gpui::Empty.into_any_element();
        }

        let label = self.formatted_label();

        let bg = cx
            .theme()
            .colors()
            .editor_background
            .blend(cx.theme().status().error.opacity(0.4));

        h_flex()
            .absolute()
            .top_0()
            .right_0()
            .p_px()
            .h_3p5()
            .min_w_3p5()
            .rounded_full()
            .justify_center()
            .text_center()
            .border_1()
            .border_color(cx.theme().colors().border)
            .bg(bg)
            .shadow_sm()
            .child(
                Label::new(label)
                    .size(LabelSize::Custom(rems_from_px(9_f32)))
                    .weight(FontWeight::MEDIUM),
            )
            .into_any_element()
    }
}

impl Component for CountBadge {
    fn scope() -> ComponentScope {
        ComponentScope::Status
    }

    fn description() -> &'static str {
        "A small, pill-shaped badge that displays a numeric count."
    }

    fn preview(_window: &mut Window, cx: &mut App) -> AnyElement {
        let container = || {
            div()
                .relative()
                .size_8()
                .border_1()
                .border_color(cx.theme().colors().border)
                .bg(cx.theme().colors().background)
        };

        v_flex()
            .gap_6()
            .child(example_group_with_title(
                "Count Badge",
                vec![
                    single_example(
                        "Basic Count",
                        container().child(CountBadge::new(3)).into_any_element(),
                    ),
                    single_example(
                        "Capped Count",
                        container().child(CountBadge::new(150)).into_any_element(),
                    ),
                    single_example(
                        "Custom Max Count",
                        container()
                            .child(CountBadge::new(15).max_count(9))
                            .into_any_element(),
                    ),
                    single_example(
                        "Hidden When Zero",
                        container()
                            .child(CountBadge::new(0).hide_when_zero(true))
                            .into_any_element(),
                    ),
                ],
            ))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_formatted_label_respects_default_cap() {
        assert_eq!(CountBadge::new(0).formatted_label(), "0");
        assert_eq!(CountBadge::new(42).formatted_label(), "42");
        assert_eq!(CountBadge::new(99).formatted_label(), "99");
        assert_eq!(CountBadge::new(100).formatted_label(), "99+");
        assert_eq!(CountBadge::new(1500).formatted_label(), "99+");
    }

    #[test]
    fn test_formatted_label_respects_custom_max_count() {
        assert_eq!(CountBadge::new(9).max_count(9).formatted_label(), "9");
        assert_eq!(CountBadge::new(10).max_count(9).formatted_label(), "9+");
        assert_eq!(CountBadge::new(500).max_count(999).formatted_label(), "500");
        assert_eq!(CountBadge::new(1000).max_count(999).formatted_label(), "999+");
        assert_eq!(CountBadge::new(1).max_count(0).formatted_label(), "0+");
    }

    #[test]
    fn test_visibility_with_hide_when_zero() {
        assert!(CountBadge::new(0).is_visible());
        assert!(CountBadge::new(5).is_visible());
        assert!(!CountBadge::new(0).hide_when_zero(true).is_visible());
        assert!(CountBadge::new(1).hide_when_zero(true).is_visible());
        assert!(CountBadge::new(0).hide_when_zero(false).is_visible());
    }
}
