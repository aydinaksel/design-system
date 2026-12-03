use std::sync::Arc;

use leptos::prelude::*;

use crate::alert::Alert;
use crate::page_arrival::{arriving_page, PageState, PageWaits};
use crate::tone::Tone;

pub type LoadedView<T> = Arc<dyn Fn(Signal<T>) -> AnyView + Send + Sync>;
pub type IdentityOf<T> = Arc<dyn Fn(&T) -> String + Send + Sync>;

#[derive(Clone, Debug, PartialEq)]
enum Arrival {
    Waiting,
    Failed(String),
    Arrived,
}

#[derive(Clone, Copy)]
struct LoadingState {
    settled: RwSignal<bool>,
    held_identity: RwSignal<Option<String>>,
    identity: Signal<Option<String>>,
}

impl LoadingState {
    fn opening_another(self) -> bool {
        let Some(requested) = self.identity.get() else {
            return false;
        };
        self.settled.get()
            && self
                .held_identity
                .with(|held| held.as_ref() != Some(&requested))
    }
}

fn arrival_of<T>(data: Option<&Result<T, String>>) -> Arrival {
    match data {
        None => Arrival::Waiting,
        Some(Err(message)) => Arrival::Failed(message.clone()),
        Some(Ok(_)) => Arrival::Arrived,
    }
}

#[component]
fn LoadedBody<T>(
    data: Signal<Option<Result<T, String>>>,
    view: LoadedView<T>,
    state: LoadingState,
    identity_of: Option<IdentityOf<T>>,
) -> impl IntoView
where
    T: Clone + Default + PartialEq + Send + Sync + 'static,
{
    let arrival = Memo::new(move |_| data.with(|data| arrival_of(data.as_ref())));
    let value = Memo::new(move |previous: Option<&T>| {
        data.with(|data| match data {
            Some(Ok(value)) => value.clone(),
            _ => previous.cloned().unwrap_or_default(),
        })
    });
    let held_identity = Memo::new(move |_| {
        let identity_of = identity_of.as_ref()?;
        data.with(|data| match data {
            Some(Ok(value)) => Some(identity_of(value)),
            _ => None,
        })
    });
    move || match arrival.get() {
        Arrival::Waiting => ().into_any(),
        Arrival::Failed(message) => {
            state.held_identity.set(state.identity.get_untracked());
            state.settled.set(true);
            view! { <Alert tone=Tone::Critical>{message}</Alert> }.into_any()
        }
        Arrival::Arrived => {
            state.held_identity.set(held_identity.get());
            state.settled.set(true);
            let view = Arc::clone(&view);
            untrack(move || view(value.into()))
        }
    }
}

#[component]
pub fn Loaded<T>(
    #[prop(into)] data: Signal<Option<Result<T, String>>>,
    view: LoadedView<T>,
    #[prop(optional, into)] identity: Signal<Option<String>>,
    #[prop(optional)] identity_of: Option<IdentityOf<T>>,
    #[prop(optional)] fill_height: bool,
) -> impl IntoView
where
    T: Clone + Default + PartialEq + Send + Sync + 'static,
{
    let state = LoadingState {
        settled: RwSignal::new(false),
        held_identity: RwSignal::new(None),
        identity,
    };
    let waits = PageWaits {
        first_load: Signal::derive(move || !state.settled.get()),
        hold: Signal::derive(move || state.opening_another()),
    };
    let frame_class = if fill_height {
        "sm:flex sm:min-h-0 sm:flex-1 sm:flex-col"
    } else {
        "min-h-[60vh]"
    };
    let page = arriving_page(waits, move || {
        view! {
            <Transition fallback=|| ()>
                <LoadedBody data=data view=view state=state identity_of=identity_of />
            </Transition>
        }
        .into_any()
    });
    let page_state = page.state;
    let busy = page.busy();
    view! {
        <div
            class=frame_class
            data-arriving-page=""
            data-page-state=move || page_state.get().attribute()
            aria-busy=busy
            inert=move || (page_state.get() == PageState::Held).then_some("")
        >
            {page.content}
            {page.spinner}
        </div>
    }
    .into_any()
}
