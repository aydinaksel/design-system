use std::sync::Arc;

use leptos::prelude::*;

use crate::alert::Alert;
use crate::tone::Tone;
use crate::waiting_spinner::{spinner_icon, WaitingSpinner, FADE_CLASS, LOADING_LABEL};

pub type LoadedView<T> = Arc<dyn Fn(Signal<T>) -> AnyView + Send + Sync>;
pub type IdentityOf<T> = Arc<dyn Fn(&T) -> String + Send + Sync>;

const FILL_HEIGHT_CLASS: &str = "sm:flex sm:min-h-0 sm:flex-1 sm:flex-col";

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

    fn waiting(self) -> bool {
        !self.settled.get() || self.opening_another()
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
    let spinner = WaitingSpinner::follow(Signal::derive(move || state.waiting()));
    let content_hidden = move || state.opening_another() || spinner.shown.get();
    let content_class = move || {
        format!(
            "{FADE_CLASS} {} {}",
            if fill_height { FILL_HEIGHT_CLASS } else { "" },
            if content_hidden() {
                "opacity-0"
            } else {
                "opacity-100"
            }
        )
    };
    let frame_class = if fill_height {
        format!("relative {FILL_HEIGHT_CLASS}")
    } else {
        "relative min-h-[60vh]".to_owned()
    };
    let spinner_class = move || {
        format!(
            "pointer-events-none fixed inset-0 z-10 flex items-center justify-center {FADE_CLASS} {}",
            spinner.opacity_class()
        )
    };
    view! {
        <div class=frame_class aria-busy=move || content_hidden().to_string()>
            <div class=content_class>
                <Transition fallback=|| ()>
                    <LoadedBody data=data view=view state=state identity_of=identity_of />
                </Transition>
            </div>
            <div class=spinner_class role="status" aria-label=LOADING_LABEL data-page-spinner="">
                {spinner_icon()}
            </div>
        </div>
    }
    .into_any()
}
