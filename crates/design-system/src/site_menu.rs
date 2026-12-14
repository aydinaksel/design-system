use std::time::Duration;

use leptos::html::Dialog;
use leptos::prelude::*;

use crate::link_hover::{rolling_label, LinkHover, LinkList, ListLink};

const OPEN_LABEL: &str = "Menu";
const CLOSE_LABEL: &str = "Close";
const MENU_NAME: &str = "Site Menu";
const MASK_CLASS: &str = "overflow-hidden pb-[0.15em] -mb-[0.15em]";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuPresentation {
    #[default]
    Drawer,
    Takeover,
}

impl MenuPresentation {
    fn exit(self) -> Duration {
        match self {
            Self::Drawer => Duration::from_millis(750),
            Self::Takeover => Duration::from_millis(500),
        }
    }
}

fn number_label(position: usize) -> String {
    format!("{:02}", position.saturating_add(1))
}

fn toggle_button(label: &'static str, crossed: bool, on_press: impl Fn() + 'static) -> AnyView {
    let lines_class = if crossed {
        "relative block size-4 before:absolute before:inset-x-0 before:top-1/2 before:h-px before:bg-current before:rotate-45 after:absolute after:inset-x-0 after:top-1/2 after:h-px after:bg-current after:-rotate-45 before:transition-transform after:transition-transform before:duration-600 after:duration-600 before:ease-sweep after:ease-sweep starting:group-data-shown/menu:before:rotate-0 starting:group-data-shown/menu:after:rotate-0 motion-reduce:before:transition-none motion-reduce:after:transition-none"
    } else {
        "relative block size-4 before:absolute before:inset-x-0 before:top-[35%] before:h-px before:bg-current after:absolute after:inset-x-0 after:top-[65%] after:h-px after:bg-current"
    };
    view! {
        <button
            type="button"
            class="inline-flex gap-3 items-center text-xs font-semibold uppercase whitespace-pre cursor-pointer focus-ring group/roll tracking-[0.06em]"
            aria-label=label
            on:click=move |_| on_press()
        >
            <span class=lines_class aria-hidden="true"></span>
            <span class="inline-flex overflow-hidden relative" aria-hidden="true">
                {rolling_label(label)}
            </span>
        </button>
    }
    .into_any()
}

fn drawer(
    links: Vec<ListLink>,
    note: Option<String>,
    close: impl Fn() + Copy + 'static,
) -> AnyView {
    view! {
        <div class="flex overflow-y-auto flex-col gap-16 p-8 h-full text-white rounded-xl sm:p-12 bg-[#3e3e43]/65 backdrop-blur-[50px]">
            {toggle_button(CLOSE_LABEL, true, close)}
            <nav aria-label=MENU_NAME class="overflow-hidden flex-1" on:click=move |_| close()>
                <div class="font-serif text-5xl font-light tracking-tight sm:text-6xl leading-[1.1]">
                    <LinkList
                        links=links
                        hover=LinkHover::Plain
                        marker=true
                        item_class="block -translate-x-full transition-transform duration-0 delay-500 ease-glide group-data-shown/menu:translate-x-0 group-data-shown/menu:duration-1000 group-data-shown/menu:delay-[calc(var(--item-order)*50ms)] starting:group-data-shown/menu:-translate-x-full motion-reduce:transition-none"
                    />
                </div>
            </nav> {note.map(|note| view! { <p class="text-sm text-white/60">{note}</p> })}
        </div>
    }
    .into_any()
}

fn takeover_name_class(in_second_column: bool) -> &'static str {
    if in_second_column {
        "font-sans font-semibold tracking-tighter text-[#091933] [-webkit-text-stroke:2px_white] [paint-order:stroke_fill]"
    } else {
        "font-serif font-light"
    }
}

fn takeover_items(links: &[ListLink], second_column_start: usize) -> AnyView {
    links
        .iter()
        .enumerate()
        .map(|(position, link)| {
            let number = number_label(position);
            let name_class = takeover_name_class(position >= second_column_start);
            view! {
                <li class="flex gap-6 items-start transition-opacity duration-300 group-has-[a:hover]/list:opacity-30 group-has-[a:focus-visible]/list:opacity-30 has-[a:hover]:opacity-100! has-[a:focus-visible]:opacity-100! motion-reduce:transition-none">
                    <span
                        class=format!("mt-3 text-lg font-semibold tracking-[0.06em] {MASK_CLASS}")
                        aria-hidden="true"
                    >
                        <span class="block transition-transform duration-500 -translate-y-[125%] ease-arrive group-data-shown/menu:translate-y-0 group-data-shown/menu:duration-1800 group-data-shown/menu:ease-sweep starting:group-data-shown/menu:translate-y-[125%] motion-reduce:transition-none">
                            {number}
                        </span>
                    </span>
                    <span class=format!("perspective-[250px] {MASK_CLASS}")>
                        <a
                            href=link.href.clone()
                            aria-current=link.current.then_some("page")
                            class=format!(
                                "block -translate-y-[125%] rotate-x-20 transition-[translate,transform] duration-500 ease-arrive group-data-shown/menu:translate-y-0 group-data-shown/menu:rotate-x-0 group-data-shown/menu:duration-1800 group-data-shown/menu:ease-sweep starting:group-data-shown/menu:translate-y-[125%] starting:group-data-shown/menu:-rotate-x-30 focus-ring motion-reduce:transition-none {name_class}",
                            )
                        >
                            {link.label.clone()}
                        </a>
                    </span>
                </li>
            }
        })
        .collect_view()
        .into_any()
}

fn takeover(
    links: &[ListLink],
    note: Option<String>,
    close: impl Fn() + Copy + 'static,
) -> AnyView {
    let halfway = links.len().div_ceil(2);
    view! {
        <div class="flex flex-col p-8 h-full sm:p-16">
            {toggle_button(CLOSE_LABEL, true, close)}
            <nav
                aria-label=MENU_NAME
                class="grid flex-1 content-center leading-none text-[clamp(3rem,7vw,5.5rem)]"
                on:click=move |_| close()
            >
                <ul
                    class="grid gap-y-4 gap-x-16 md:grid-flow-col group/list md:grid-rows-[repeat(var(--menu-rows),auto)]"
                    style=format!("--menu-rows: {halfway}")
                >
                    {takeover_items(links, halfway)}
                </ul>
            </nav>
            {note
                .map(|note| {
                    view! {
                        <p class=format!("text-xs font-semibold tracking-[0.06em] {MASK_CLASS}")>
                            <span class="block transition-transform duration-500 -translate-y-[125%] ease-arrive group-data-shown/menu:translate-y-0 group-data-shown/menu:duration-1800 group-data-shown/menu:ease-sweep starting:group-data-shown/menu:translate-y-[125%] motion-reduce:transition-none">
                                {note}
                            </span>
                        </p>
                    }
                })}
        </div>
    }
    .into_any()
}

fn dialog_class(presentation: MenuPresentation) -> &'static str {
    match presentation {
        MenuPresentation::Drawer => "group/menu fixed inset-y-0 left-0 m-0 p-2 h-dvh max-h-none w-[min(44rem,100vw)] max-w-none bg-transparent backdrop:bg-transparent -translate-x-full transition-[translate] duration-750 ease-[cubic-bezier(0.38,0.005,0.215,1)] data-shown:translate-x-0 data-shown:duration-1000 data-shown:ease-answer starting:data-shown:-translate-x-full focus:outline-none motion-reduce:transition-none",
        MenuPresentation::Takeover => "group/menu fixed inset-0 m-0 p-0 w-screen h-dvh max-w-none max-h-none text-white bg-[#091933] backdrop:bg-transparent opacity-0 transition-[opacity] duration-200 delay-300 ease-linear data-shown:opacity-100 data-shown:delay-0 starting:data-shown:opacity-0 focus:outline-none motion-reduce:transition-none",
    }
}

#[component]
pub fn SiteMenu(
    links: Vec<ListLink>,
    #[prop(optional)] presentation: MenuPresentation,
    #[prop(optional, into)] note: Option<String>,
) -> impl IntoView {
    let dialog: NodeRef<Dialog> = NodeRef::new();
    let shown = RwSignal::new(false);
    let open = move || {
        if let Some(element) = dialog.get_untracked() {
            element.show_modal().unwrap_or_default();
            shown.set(true);
        }
    };
    let close = move || {
        shown.set(false);
        set_timeout(
            move || {
                if shown.get_untracked() {
                    return;
                }
                if let Some(element) = dialog.get_untracked() {
                    element.close();
                }
            },
            presentation.exit(),
        );
    };
    let contents = match presentation {
        MenuPresentation::Drawer => drawer(links, note, close),
        MenuPresentation::Takeover => takeover(&links, note, close),
    };
    view! {
        {toggle_button(OPEN_LABEL, false, open)}
        <dialog
            node_ref=dialog
            closedby="any"
            aria-label=MENU_NAME
            class=dialog_class(presentation)
            data-shown=move || shown.get().then_some("")
            on:cancel=move |event: leptos::ev::Event| {
                event.prevent_default();
                close();
            }
        >
            {contents}
        </dialog>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_links_from_one_with_two_digits() {
        assert_eq!(number_label(0), "01");
        assert_eq!(number_label(8), "09");
        assert_eq!(number_label(11), "12");
    }
}
