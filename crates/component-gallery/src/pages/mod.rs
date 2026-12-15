pub mod actions;
pub mod activity;
pub mod articles;
pub mod behaviour_checks;
pub mod business_charts;
pub mod chart_arrival;
pub mod charts;
mod choices;
pub mod client_side_table;
pub mod component;
pub mod content;
pub mod detail_page;
pub mod editable_table;
pub mod editorial;
pub mod effects;
pub mod files;
pub mod forms;
pub mod index;
pub mod line_items;
pub mod motion;
pub mod new_document;
pub mod overlays;
pub mod page_loading;
pub mod period_filter;
pub mod popovers;
pub mod quick_filters;
pub mod row_selection;
pub mod sidebar;
pub mod slab_generator;
pub mod stone;
pub mod surfaces;
pub mod tables;

use leptos::prelude::*;

pub(crate) const ROWS_PER_PAGE: u32 = 48;
#[cfg(feature = "ssr")]
pub(crate) const SIMULATED_LATENCY_MILLISECONDS: u64 = 300;

pub(crate) const STONE_FACETS: [design_system::table::ServerFacet; 5] = [
    design_system::table::ServerFacet::new("material", "Material"),
    design_system::table::ServerFacet::new("color_family", "Color Family"),
    design_system::table::ServerFacet::new("finish", "Finish"),
    design_system::table::ServerFacet::new("size", "Size"),
    design_system::table::ServerFacet::new("warehouse", "Warehouse"),
];

pub(crate) fn section(title: &'static str, content: AnyView) -> AnyView {
    view! {
        <section class="space-y-3">
            <h2 class="text-xs font-semibold tracking-wide text-gray-500 uppercase">{title}</h2>
            <div class="p-6 rounded-xl border border-edge">{content}</div>
        </section>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_rail_offers_every_facet_the_fake_data_counts() {
        let offered: Vec<&str> = super::STONE_FACETS
            .iter()
            .map(|facet| facet.column_key)
            .collect();

        assert_eq!(offered, crate::fake_data::FACET_KEYS);
    }
}
