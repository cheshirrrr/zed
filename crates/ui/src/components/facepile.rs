use crate::component_prelude::*;
use crate::prelude::*;
use gpui::{AnyElement, StyleRefinement};
use smallvec::SmallVec;

use super::Avatar;

/// An element that displays a collection of (usually) faces stacked
/// horizontally, with the left-most face on top, visually descending
/// from left to right.
///
/// Facepiles are used to display a group of people or things,
/// such as a list of participants in a collaboration session.
///
/// # Examples
///
/// ## Default
///
/// A default, horizontal facepile.
///
/// ```
/// use gpui::IntoElement;
/// use ui::{Avatar, Facepile, EXAMPLE_FACES};
///
/// let facepile = Facepile::new(
///     EXAMPLE_FACES.iter().take(3).map(|&url|
///         Avatar::new(url).into_any_element()).collect()
/// );
/// ```
#[derive(IntoElement, Documented, RegisterComponent)]
pub struct Facepile {
    base: Div,
    faces: SmallVec<[AnyElement; 2]>,
    max_faces: Option<usize>,
}

impl Facepile {
    /// Creates a new empty facepile.
    pub fn empty() -> Self {
        Self::new(SmallVec::new())
    }

    /// Creates a new facepile with the given faces.
    pub fn new(faces: SmallVec<[AnyElement; 2]>) -> Self {
        Self {
            base: div(),
            faces,
            max_faces: None,
        }
    }

    /// Limits the number of rendered faces and displays a `+N` badge for any remaining faces.
    pub fn max_faces(mut self, max_faces: usize) -> Self {
        self.max_faces = Some(max_faces);
        self
    }

    /// Returns the number of hidden faces when `max_faces` is exceeded.
    pub fn overflow_count(&self) -> usize {
        self.visible_and_overflow_counts().1
    }

    fn visible_and_overflow_counts(&self) -> (usize, usize) {
        let total = self.faces.len();
        match self.max_faces {
            Some(limit) if total > limit => (limit, total - limit),
            _ => (total, 0),
        }
    }
}

impl ParentElement for Facepile {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.faces.extend(elements);
    }
}

// Style methods.
impl Facepile {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }

    gpui::padding_style_methods!({
        visibility: pub
    });
}

impl RenderOnce for Facepile {
    fn render(mut self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (visible_count, overflow_count) = self.visible_and_overflow_counts();
        self.faces.truncate(visible_count);

        // Lay the faces out in reverse so they overlap in the desired order (left to right, front to back)
        self.base
            .flex()
            .flex_row_reverse()
            .items_center()
            .justify_start()
            .when(overflow_count > 0, |this| {
                this.child(
                    h_flex()
                        .when(visible_count > 0, |div| div.ml_neg_1())
                        .px_1()
                        .h_4()
                        .rounded_full()
                        .items_center()
                        .justify_center()
                        .border_1()
                        .border_color(cx.theme().colors().border)
                        .bg(cx.theme().colors().element_background)
                        .child(
                            Label::new(format!("+{overflow_count}"))
                                .size(LabelSize::XSmall)
                                .color(Color::Muted),
                        ),
                )
            })
            .children(
                self.faces
                    .into_iter()
                    .enumerate()
                    .rev()
                    .map(|(ix, player)| div().when(ix > 0, |div| div.ml_neg_1()).child(player)),
            )
    }
}

pub const EXAMPLE_FACES: [&str; 6] = [
    "https://avatars.githubusercontent.com/u/326587?s=60&v=4",
    "https://avatars.githubusercontent.com/u/2280405?s=60&v=4",
    "https://avatars.githubusercontent.com/u/1789?s=60&v=4",
    "https://avatars.githubusercontent.com/u/67129314?s=60&v=4",
    "https://avatars.githubusercontent.com/u/482957?s=60&v=4",
    "https://avatars.githubusercontent.com/u/1714999?s=60&v=4",
];

impl Component for Facepile {
    fn scope() -> ComponentScope {
        ComponentScope::Collaboration
    }

    fn description() -> &'static str {
        "Displays a collection of avatars or initials in a compact format. \
        Often used to represent active collaborators or a subset of contributors."
    }

    fn preview(_window: &mut Window, _cx: &mut App) -> AnyElement {
        v_flex()
            .gap_6()
            .children(vec![example_group_with_title(
                "Facepile Examples",
                vec![
                    single_example(
                        "Default",
                        Facepile::new(
                            EXAMPLE_FACES
                                .iter()
                                .map(|&url| Avatar::new(url).into_any_element())
                                .collect(),
                        )
                        .into_any_element(),
                    ),
                    single_example(
                        "Custom Size",
                        Facepile::new(
                            EXAMPLE_FACES
                                .iter()
                                .map(|&url| Avatar::new(url).size(px(24.)).into_any_element())
                                .collect(),
                        )
                        .into_any_element(),
                    ),
                    single_example(
                        "With Overflow Limit",
                        Facepile::new(
                            EXAMPLE_FACES
                                .iter()
                                .map(|&url| Avatar::new(url).into_any_element())
                                .collect(),
                        )
                        .max_faces(3)
                        .into_any_element(),
                    ),
                ],
            )])
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_facepile(count: usize) -> Facepile {
        let faces = (0..count).map(|_| div().into_any_element()).collect();
        Facepile::new(faces)
    }

    #[test]
    fn test_unlimited_facepile_has_no_overflow() {
        let facepile = sample_facepile(5);
        assert_eq!(facepile.visible_and_overflow_counts(), (5, 0));
        assert_eq!(facepile.overflow_count(), 0);
    }

    #[test]
    fn test_max_faces_truncates_and_counts_overflow() {
        let facepile = sample_facepile(6).max_faces(4);
        assert_eq!(facepile.visible_and_overflow_counts(), (4, 2));
        assert_eq!(facepile.overflow_count(), 2);

        let exact_fit = sample_facepile(4).max_faces(4);
        assert_eq!(exact_fit.visible_and_overflow_counts(), (4, 0));

        let under_limit = sample_facepile(2).max_faces(4);
        assert_eq!(under_limit.visible_and_overflow_counts(), (2, 0));
    }

    #[test]
    fn test_max_faces_zero_and_empty_facepile() {
        let zero_limit = sample_facepile(3).max_faces(0);
        assert_eq!(zero_limit.visible_and_overflow_counts(), (0, 3));

        let empty = Facepile::empty().max_faces(3);
        assert_eq!(empty.visible_and_overflow_counts(), (0, 0));
    }
}
