use leptos::ev::PointerEvent;
use leptos::html::Span;
use leptos::prelude::*;

const PULL_FRACTION: f64 = 0.3;
const MOUSE_POINTER: &str = "mouse";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Pull {
    horizontal_pixels: f64,
    vertical_pixels: f64,
}

impl Pull {
    fn toward(pointer: (f64, f64), centre: (f64, f64)) -> Self {
        Self {
            horizontal_pixels: (pointer.0 - centre.0) * PULL_FRACTION,
            vertical_pixels: (pointer.1 - centre.1) * PULL_FRACTION,
        }
    }

    fn style(self) -> String {
        format!(
            "--pull-x: {}px; --pull-y: {}px",
            self.horizontal_pixels, self.vertical_pixels
        )
    }
}

#[component]
pub fn Magnetic(children: Children) -> impl IntoView {
    let field: NodeRef<Span> = NodeRef::new();
    let pull = RwSignal::new(None::<Pull>);
    let follow_pointer = move |event: PointerEvent| {
        if event.pointer_type() != MOUSE_POINTER {
            return;
        }
        let Some(element) = field.get_untracked() else {
            return;
        };
        let bounds = element.get_bounding_client_rect();
        let centre = (
            bounds.left() + bounds.width() / 2.0,
            bounds.top() + bounds.height() / 2.0,
        );
        let pointer = (f64::from(event.client_x()), f64::from(event.client_y()));
        pull.set(Some(Pull::toward(pointer, centre)));
    };
    view! {
        <span
            node_ref=field
            class="inline-block p-4 -m-4"
            on:pointermove=follow_pointer
            on:pointerleave=move |_| pull.set(None)
        >
            <span
                class="inline-block duration-700 transition-[translate] ease-spring translate-x-(--pull-x) translate-y-(--pull-y) data-pulling:duration-150 data-pulling:ease-answer motion-reduce:translate-none"
                data-pulling=move || pull.get().map(|_| "")
                style=move || pull.get().unwrap_or_default().style()
            >
                {children()}
            </span>
        </span>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pulls_a_fraction_of_the_way_toward_the_pointer() {
        let pull = Pull::toward((150.0, 80.0), (100.0, 100.0));

        assert_eq!(
            pull,
            Pull {
                horizontal_pixels: 15.0,
                vertical_pixels: -6.0,
            }
        );
    }

    #[test]
    fn rests_when_the_pointer_is_at_the_centre() {
        assert_eq!(Pull::toward((40.0, 40.0), (40.0, 40.0)), Pull::default());
    }

    #[test]
    fn writes_the_pull_as_custom_properties() {
        let pull = Pull {
            horizontal_pixels: 12.0,
            vertical_pixels: -3.5,
        };

        assert_eq!(pull.style(), "--pull-x: 12px; --pull-y: -3.5px");
    }
}
