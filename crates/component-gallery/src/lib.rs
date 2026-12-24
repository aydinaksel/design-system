#![cfg_attr(
    not(feature = "ssr"),
    expect(
        clippy::unused_async_trait_impl,
        reason = "without ssr, #[server] from server_fn_macro 0.8.12 generates an async run_body stub that never awaits"
    )
)]

pub mod app;
pub mod contents;
pub mod deliberate_failure;
pub mod fake_data;
pub mod layout;
pub mod pages;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use crate::app::App;
    console_error_panic_hook::set_once();
    design_system::hydrate(App);
}
