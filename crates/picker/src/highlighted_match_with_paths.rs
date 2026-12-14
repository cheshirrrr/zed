use ui::{HighlightedLabel, prelude::*};

#[derive(Clone)]
pub struct HighlightedMatchWithPaths {
    pub prefix: Option<SharedString>,
    pub match_label: HighlightedMatch,
    pub paths: Vec<HighlightedMatch>,
    pub active: bool,
}

#[derive(Debug, Clone, IntoElement)]
pub struct HighlightedMatch {
    pub text: String,
    pub highlight_positions: Vec<usize>,
    pub color: Color,
}

impl HighlightedMatch {
    pub fn join(components: impl Iterator<Item = Self>, separator: &str) -> Self {
        // Track a running byte offset and insert separators between parts.
        let mut first = true;
        let mut byte_offset = 0;
        let mut text = String::new();
        let mut highlight_positions = Vec::new();
        for component in components {
            if component.text.is_empty() {
                continue;
            }
            if !first {
                text.push_str(separator);
                byte_offset += separator.len();
            }
            first = false;

            highlight_positions.extend(
                component
                    .highlight_positions
                    .iter()
                    .copied()
                    .filter(|&position| {
                        position < component.text.len() && component.text.is_char_boundary(position)
                    })
                    .map(|position| position + byte_offset),
            );
            text.push_str(&component.text);
            byte_offset += component.text.len();
        }

        Self {
            text,
            highlight_positions,
            color: Color::Default,
        }
    }

    pub fn color(self, color: Color) -> Self {
        Self { color, ..self }
    }
}
impl RenderOnce for HighlightedMatch {
    fn render(self, _window: &mut Window, _: &mut App) -> impl IntoElement {
        HighlightedLabel::new(self.text, self.highlight_positions)
            .single_line()
            .color(self.color)
            .truncate()
    }
}

impl HighlightedMatchWithPaths {
    pub fn render_paths_children(&mut self, element: Div) -> Div {
        element.children(self.paths.clone().into_iter().map(|path| {
            HighlightedLabel::new(path.text, path.highlight_positions)
                .single_line()
                .size(LabelSize::Small)
                .color(Color::Muted)
        }))
    }

    pub fn is_active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}

impl RenderOnce for HighlightedMatchWithPaths {
    fn render(mut self, _window: &mut Window, _: &mut App) -> impl IntoElement {
        v_flex()
            .min_w_0()
            .child(
                h_flex()
                    .gap_1()
                    .child(self.match_label.clone())
                    .when_some(self.prefix.as_ref(), |this, prefix| {
                        this.child(Label::new(format!("({})", prefix)).color(Color::Muted))
                    })
                    .when(self.active, |this| {
                        this.child(
                            Icon::new(IconName::Check)
                                .size(IconSize::Small)
                                .color(Color::Accent),
                        )
                    }),
            )
            .when(!self.paths.is_empty(), |this| {
                self.render_paths_children(this)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_offsets_positions_by_bytes_not_chars() {
        // "αβγ" is 3 Unicode scalar values, 6 bytes in UTF-8.
        let left_text = "αβγ".to_string();
        let right_text = "label".to_string();
        let left = HighlightedMatch {
            text: left_text,
            highlight_positions: vec![],
            color: Color::Default,
        };
        let right = HighlightedMatch {
            text: right_text,
            highlight_positions: vec![0, 1],
            color: Color::Default,
        };
        let joined = HighlightedMatch::join([left, right].into_iter(), "");

        assert!(
            joined
                .highlight_positions
                .iter()
                .all(|&p| joined.text.is_char_boundary(p)),
            "join produced non-boundary positions {:?} for text {:?}",
            joined.highlight_positions,
            joined.text
        );
    }

    #[test]
    fn join_skips_empty_components_without_extra_separators() {
        let components = [
            HighlightedMatch {
                text: String::new(),
                highlight_positions: vec![0],
                color: Color::Default,
            },
            HighlightedMatch {
                text: "src".to_string(),
                highlight_positions: vec![0],
                color: Color::Default,
            },
            HighlightedMatch {
                text: String::new(),
                highlight_positions: vec![],
                color: Color::Default,
            },
            HighlightedMatch {
                text: "main.rs".to_string(),
                highlight_positions: vec![0, 4],
                color: Color::Default,
            },
            HighlightedMatch {
                text: String::new(),
                highlight_positions: vec![],
                color: Color::Default,
            },
        ];

        let joined = HighlightedMatch::join(components.into_iter(), " / ");
        assert_eq!(joined.text, "src / main.rs");
        assert_eq!(joined.highlight_positions, vec![0, 6, 10]);
    }

    #[test]
    fn join_filters_invalid_highlight_positions() {
        let component = HighlightedMatch {
            text: "αβ".to_string(),
            highlight_positions: vec![0, 1, 2, 4, 10],
            color: Color::Default,
        };

        let joined = HighlightedMatch::join([component].into_iter(), ", ");
        assert_eq!(joined.text, "αβ");
        assert_eq!(joined.highlight_positions, vec![0, 2]);
    }

    #[test]
    fn join_with_all_empty_components_returns_empty() {
        let components = [
            HighlightedMatch {
                text: String::new(),
                highlight_positions: vec![],
                color: Color::Default,
            },
            HighlightedMatch {
                text: String::new(),
                highlight_positions: vec![],
                color: Color::Default,
            },
        ];

        let joined = HighlightedMatch::join(components.into_iter(), ", ");
        assert!(joined.text.is_empty());
        assert!(joined.highlight_positions.is_empty());
    }
}
