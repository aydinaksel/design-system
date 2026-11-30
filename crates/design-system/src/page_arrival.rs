use leptos::context::Provider;
use leptos::prelude::*;

use crate::element_key::ElementKey;
use crate::waiting_spinner::{centred_spinner, WaitingSpinner};

#[derive(Clone, Copy)]
struct Wait {
    key: ElementKey,
    waiting: Signal<bool>,
}

fn any_waiting(waits: RwSignal<Vec<Wait>>) -> bool {
    waits.with(|waits| {
        waits
            .iter()
            .any(|wait| wait.waiting.try_get().unwrap_or(false))
    })
}

fn add_wait(waits: RwSignal<Vec<Wait>>, waiting: Signal<bool>) {
    let key = ElementKey::next();
    waits.update(|waits| waits.push(Wait { key, waiting }));
    on_cleanup(move || {
        waits.try_update(|waits| waits.retain(|wait| wait.key != key));
    });
}

fn already_on_screen() -> bool {
    cfg!(feature = "ssr")
        || Owner::current_shared_context().is_some_and(|context| context.during_hydration())
}

#[derive(Clone, Copy)]
pub(crate) struct PageArrival {
    first_loads: RwSignal<Vec<Wait>>,
    holds: RwSignal<Vec<Wait>>,
    arrived: RwSignal<bool>,
}

impl PageArrival {
    fn new(arrived: bool) -> Self {
        Self {
            first_loads: RwSignal::new(Vec::new()),
            holds: RwSignal::new(Vec::new()),
            arrived: RwSignal::new(arrived),
        }
    }

    fn arriving_above() -> Option<Self> {
        use_context::<Self>().filter(|page| !page.arrived.get_untracked())
    }

    pub(crate) fn join(first_load: Signal<bool>) -> bool {
        let Some(page) = Self::arriving_above() else {
            return false;
        };
        add_wait(page.first_loads, first_load);
        true
    }

    fn hidden(self) -> bool {
        !self.arrived.get() || any_waiting(self.holds)
    }

    fn waiting(self) -> bool {
        self.hidden() && (any_waiting(self.first_loads) || any_waiting(self.holds))
    }

    fn arrive_once_loaded(self) {
        Effect::new(move |_| {
            if !self.arrived.get() && !any_waiting(self.first_loads) {
                self.arrived.set(true);
            }
        });
    }
}

#[derive(Clone, Copy)]
pub(crate) struct PageWaits {
    pub(crate) first_load: Signal<bool>,
    pub(crate) hold: Signal<bool>,
}

impl PageWaits {
    pub(crate) fn nothing_to_load() -> Self {
        Self {
            first_load: Signal::stored(false),
            hold: Signal::stored(false),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PageState {
    Shown,
    Hidden,
    Arrived,
}

impl PageState {
    pub(crate) fn attribute(self) -> &'static str {
        match self {
            Self::Shown => "shown",
            Self::Hidden => "hidden",
            Self::Arrived => "arrived",
        }
    }
}

pub(crate) struct ArrivalView {
    pub(crate) state: Memo<PageState>,
    pub(crate) content: AnyView,
    pub(crate) spinner: AnyView,
}

impl ArrivalView {
    pub(crate) fn busy(&self) -> impl Fn() -> String + Send + Sync + 'static {
        let state = self.state;
        move || (state.get() == PageState::Hidden).to_string()
    }
}

pub(crate) fn arriving_page(
    waits: PageWaits,
    content: impl FnOnce() -> AnyView + Send + 'static,
) -> ArrivalView {
    let outer = PageArrival::arriving_above();
    let page = PageArrival::new(outer.is_some() || already_on_screen());
    if let Some(outer) = outer {
        add_wait(outer.first_loads, waits.first_load);
    } else {
        add_wait(page.first_loads, waits.first_load);
        page.arrive_once_loaded();
    }
    add_wait(page.holds, waits.hold);
    let state = Memo::new(move |previous: Option<&PageState>| {
        if page.hidden() {
            PageState::Hidden
        } else if previous.is_some_and(|previous| *previous != PageState::Shown) {
            PageState::Arrived
        } else {
            PageState::Shown
        }
    });
    let spinner = centred_spinner(
        WaitingSpinner::follow(Signal::derive(move || page.waiting())),
        "inset-0",
    );
    let content = if outer.is_some() {
        content()
    } else {
        view! { <Provider value=page>{content()}</Provider> }.into_any()
    };
    ArrivalView {
        state,
        content,
        spinner,
    }
}

#[component]
pub fn ArrivingPage(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let page = arriving_page(PageWaits::nothing_to_load(), children);
    let state = page.state;
    let busy = page.busy();
    view! {
        <main
            class=class
            data-arriving-page=""
            data-page-state=move || state.get().attribute()
            aria-busy=busy
        >
            {page.content}
            {page.spinner}
        </main>
    }
}
