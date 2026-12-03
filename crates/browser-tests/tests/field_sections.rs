#![cfg(target_arch = "wasm32")]

wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

#[cfg(test)]
mod field_sections {
    use design_system::{
        ADDRESS_VALUE_LINES, FieldGrid, FieldRow, FieldRowLayout, FieldSection, address_value,
    };
    use leptos::prelude::*;
    use wasm_bindgen::JsCast;
    use wasm_bindgen_test::wasm_bindgen_test;
    use web_sys::{Element, HtmlElement};

    const STYLESHEET: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../target/browser-tests.css"
    ));
    const LONG_ITEM_NAME: &str = "Travertine Versailles Pattern Set, Tumbled, Unfilled and Sealed";
    const WAREHOUSE_ADDRESS: &str =
        "Unit 4, Riverside Park\n2210 Alondra Boulevard\nParamount, CA 90723\nUnited States";

    fn host_with_styles() -> HtmlElement {
        let document = document();
        let style = document.create_element("style").unwrap();
        style.set_text_content(Some(STYLESHEET));
        document.head().unwrap().append_child(&style).unwrap();
        let host = document.create_element("div").unwrap();
        document.body().unwrap().append_child(&host).unwrap();
        host.unchecked_into()
    }

    fn rounded_pixels(value: f64) -> i64 {
        format!("{value:.0}").parse().unwrap()
    }

    fn shape(host: &Element) -> Vec<i64> {
        let sections = host.query_selector_all("section").unwrap();
        (0..sections.length())
            .filter_map(|index| sections.item(index))
            .filter_map(|node| node.dyn_into::<Element>().ok())
            .flat_map(|section| {
                let labels = section.query_selector_all("dt").unwrap();
                let label_tops: Vec<i64> = (0..labels.length())
                    .filter_map(|index| labels.item(index))
                    .filter_map(|node| node.dyn_into::<Element>().ok())
                    .map(|label| rounded_pixels(label.get_bounding_client_rect().top()))
                    .collect();
                std::iter::once(rounded_pixels(section.get_bounding_client_rect().height()))
                    .chain(label_tops)
            })
            .collect()
    }

    fn visible_placeholders(host: &Element) -> u32 {
        let placeholders = host.query_selector_all("[data-value-placeholder]").unwrap();
        let mut visible: u32 = 0;
        for index in 0..placeholders.length() {
            let shown = placeholders
                .item(index)
                .and_then(|node| node.dyn_into::<Element>().ok())
                .is_some_and(|placeholder| placeholder.get_bounding_client_rect().height() > 0.0);
            if shown {
                visible = visible.checked_add(1).unwrap();
            }
        }
        visible
    }

    #[wasm_bindgen_test]
    async fn a_loading_field_section_keeps_its_shape() {
        let host = host_with_styles();
        let loading = RwSignal::new(false);
        let _mounted = mount_to(host.clone(), move || {
            view! {
                <FieldGrid>
                    <FieldSection title="Identity" loading=loading>
                        <FieldRow label="SKU">"TRVT-024"</FieldRow>
                        <FieldRow label="Item Name">{LONG_ITEM_NAME}</FieldRow>
                    </FieldSection>
                    <FieldSection title="Warehouse" loading=loading>
                        <FieldRow
                            label="Warehouse Address"
                            layout=FieldRowLayout::WholeSection
                            value_lines=ADDRESS_VALUE_LINES
                        >
                            {address_value(Some(WAREHOUSE_ADDRESS.to_owned()))}
                        </FieldRow>
                    </FieldSection>
                </FieldGrid>
            }
        });
        leptos::task::tick().await;
        let loaded = shape(&host);
        assert!(!loaded.is_empty(), "nothing was measured");

        loading.set(true);
        leptos::task::tick().await;
        assert_eq!(shape(&host), loaded, "loading moved the sections");
        assert!(
            visible_placeholders(&host) > 0,
            "no value placeholders showed while loading"
        );

        loading.set(false);
        leptos::task::tick().await;
        assert_eq!(
            shape(&host),
            loaded,
            "the arriving values moved the sections"
        );
    }
}
