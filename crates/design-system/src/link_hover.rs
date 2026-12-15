use leptos::ev::PointerEvent;
use leptos::html::Li;
use leptos::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LinkHover {
    #[default]
    UnderlineSweep,
    UnderlineDraw,
    LetterRoll,
    Plain,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListLink {
    pub label: String,
    pub href: String,
    pub current: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct MarkerPlace {
    offset_pixels: f64,
    height_pixels: f64,
}

impl MarkerPlace {
    fn style(self) -> String {
        format!(
            "--marker-offset: {}px; --marker-height: {}px",
            self.offset_pixels, self.height_pixels
        )
    }
}

fn link_hover_class(hover: LinkHover) -> &'static str {
    match hover {
        LinkHover::UnderlineSweep => "relative inline-block focus-ring after:absolute after:inset-x-0 after:-bottom-px after:h-px after:origin-right after:scale-x-0 after:bg-current after:transition-transform after:duration-300 after:ease-answer hover:after:origin-left hover:after:scale-x-100 focus-visible:after:origin-left focus-visible:after:scale-x-100 motion-reduce:after:transition-none",
        LinkHover::UnderlineDraw => "relative inline-block pb-1 focus-ring before:absolute before:inset-x-0 before:bottom-0 before:h-px before:bg-current before:opacity-20 after:absolute after:inset-x-0 after:bottom-0 after:h-px after:origin-left after:scale-x-0 after:bg-current after:transition-transform after:duration-1400 after:ease-sweep hover:after:scale-x-100 focus-visible:after:scale-x-100 motion-reduce:after:transition-none",
        LinkHover::LetterRoll => "group/roll relative inline-flex overflow-hidden whitespace-pre focus-ring motion-reduce:hover:opacity-60",
        LinkHover::Plain => "inline-block focus-ring",
    }
}

fn rolling_letters(label: &str, arriving: bool) -> AnyView {
    let letter_class = if arriving {
        "inline-block translate-y-[101%] transition-transform duration-900 ease-sweep delay-[calc(var(--letter-order)*20ms)] motion-safe:group-hover/roll:translate-y-0 motion-safe:group-focus-visible/roll:translate-y-0"
    } else {
        "inline-block transition-transform duration-900 ease-sweep delay-[calc(var(--letter-order)*20ms)] motion-safe:group-hover/roll:-translate-y-[101%] motion-safe:group-focus-visible/roll:-translate-y-[101%]"
    };
    let row_class = if arriving {
        "flex absolute inset-0 motion-reduce:hidden"
    } else {
        "flex"
    };
    let letters = label
        .chars()
        .enumerate()
        .map(|(order, letter)| {
            view! {
                <span class=letter_class style=format!("--letter-order: {order}")>
                    {letter.to_string()}
                </span>
            }
        })
        .collect_view();
    view! {
        <span class=row_class aria-hidden="true">
            {letters}
        </span>
    }
    .into_any()
}

pub(crate) fn rolling_label(label: &str) -> AnyView {
    view! {
        {rolling_letters(label, false)}
        {rolling_letters(label, true)}
    }
    .into_any()
}

fn link_contents(label: &str, hover: LinkHover) -> AnyView {
    match hover {
        LinkHover::LetterRoll => rolling_label(label),
        LinkHover::UnderlineSweep | LinkHover::UnderlineDraw | LinkHover::Plain => {
            label.to_owned().into_any()
        }
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "component props arrive by value"
)]
#[component]
pub fn HoverLink(
    #[prop(into)] href: String,
    #[prop(into)] label: String,
    #[prop(optional)] hover: LinkHover,
    #[prop(optional)] current: bool,
) -> impl IntoView {
    let spoken_label = (hover == LinkHover::LetterRoll).then(|| label.clone());
    view! {
        <a
            href=href
            class=link_hover_class(hover)
            aria-label=spoken_label
            aria-current=current.then_some("page")
        >
            {link_contents(&label, hover)}
        </a>
    }
    .into_any()
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "component props arrive by value"
)]
#[component]
pub fn LinkList(
    links: Vec<ListLink>,
    #[prop(optional)] hover: LinkHover,
    #[prop(optional)] marker: bool,
    #[prop(optional)] item_class: &'static str,
) -> impl IntoView {
    let place = RwSignal::new(MarkerPlace::default());
    let shown = RwSignal::new(false);
    let items = links
        .iter()
        .enumerate()
        .map(|(order, link)| {
            let item: NodeRef<Li> = NodeRef::new();
            let point_at = move || {
                let Some(element) = item.get_untracked() else {
                    return;
                };
                place.set(MarkerPlace {
                    offset_pixels: f64::from(element.offset_top()),
                    height_pixels: f64::from(element.offset_height()),
                });
                shown.set(true);
            };
            view! {
                <li
                    node_ref=item
                    class="block transition-opacity duration-300 group-has-[a:hover]/list:opacity-40 group-has-[a:focus-visible]/list:opacity-40 has-[a:hover]:opacity-100! has-[a:focus-visible]:opacity-100! motion-reduce:transition-none"
                    on:pointerenter=move |_: PointerEvent| point_at()
                    on:focusin=move |_| point_at()
                >
                    <span class=item_class style=format!("--item-order: {order}")>
                        <HoverLink
                            href=link.href.clone()
                            label=link.label.clone()
                            hover=hover
                            current=link.current
                        />
                    </span>
                </li>
            }
        })
        .collect_view();
    let marker_view = marker.then(|| {
        view! {
            <span
                aria-hidden="true"
                class="absolute inset-y-0 left-0 w-px bg-current opacity-20"
            ></span>
            <span
                aria-hidden="true"
                class="absolute left-0 top-1/2 w-px h-0 bg-current transition-[top,translate,height] duration-750 ease-answer data-shown:top-0 data-shown:h-(--marker-height) data-shown:translate-y-(--marker-offset) motion-reduce:transition-none"
                data-shown=move || shown.get().then_some("")
                style=move || place.get().style()
            ></span>
        }
    });
    view! {
        <ul
            class=if marker { "group/list relative pl-6" } else { "group/list relative" }
            on:pointerleave=move |_| shown.set(false)
            on:focusout=move |_| shown.set(false)
        >
            {marker_view}
            {items}
        </ul>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_marker_place_as_custom_properties() {
        let place = MarkerPlace {
            offset_pixels: 64.0,
            height_pixels: 58.5,
        };

        assert_eq!(
            place.style(),
            "--marker-offset: 64px; --marker-height: 58.5px"
        );
    }

    #[test]
    fn every_hover_has_its_own_classes() {
        let hovers = [
            LinkHover::UnderlineSweep,
            LinkHover::UnderlineDraw,
            LinkHover::LetterRoll,
            LinkHover::Plain,
        ];
        let classes: std::collections::HashSet<&str> = hovers
            .iter()
            .map(|hover| link_hover_class(*hover))
            .collect();

        assert_eq!(classes.len(), hovers.len());
    }
}
