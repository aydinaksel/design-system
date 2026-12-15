use leptos::prelude::*;

const ROMAN_NUMERALS: [(usize, &str); 13] = [
    (1000, "M"),
    (900, "CM"),
    (500, "D"),
    (400, "CD"),
    (100, "C"),
    (90, "XC"),
    (50, "L"),
    (40, "XL"),
    (10, "X"),
    (9, "IX"),
    (5, "V"),
    (4, "IV"),
    (1, "I"),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectRow {
    pub title: String,
    pub href: String,
    pub thumbnails: Vec<ProjectThumbnail>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectThumbnail {
    pub url: String,
    pub description: String,
}

fn roman_numeral(number: usize) -> String {
    let mut remaining = number;
    let mut numeral = String::new();
    for (value, symbol) in ROMAN_NUMERALS {
        while remaining >= value {
            numeral.push_str(symbol);
            remaining = remaining.saturating_sub(value);
        }
    }
    numeral
}

fn thumbnails(row: &ProjectRow) -> AnyView {
    row.thumbnails
        .iter()
        .enumerate()
        .map(|(order, thumbnail)| {
            view! {
                <img
                    src=thumbnail.url.clone()
                    alt=thumbnail.description.clone()
                    loading="lazy"
                    class="object-cover w-auto opacity-0 transition-[opacity,scale] duration-[300ms,500ms] ease-glide scale-80 aspect-3/2 h-[0.8em] bg-current/5 delay-[calc(var(--thumbnail-order)*40ms)] motion-reduce:transition-none motion-reduce:scale-100 group-hover/row:opacity-100 group-hover/row:scale-100"
                    style=format!("--thumbnail-order: {order}")
                />
            }
        })
        .collect_view()
        .into_any()
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "component props arrive by value"
)]
#[component]
pub fn ProjectList(rows: Vec<ProjectRow>) -> impl IntoView {
    let items = rows
        .iter()
        .enumerate()
        .map(|(position, row)| {
            let numeral = roman_numeral(position.saturating_add(1));
            view! {
                <li class="relative py-2 -mt-px text-center xl:grid xl:gap-x-6 xl:items-center first:mt-0 group/row before:absolute before:inset-x-0 before:top-0 before:h-px before:scale-x-0 before:bg-current/15 before:transition-transform before:duration-1000 before:ease-glide after:absolute after:inset-x-0 after:bottom-0 after:h-px after:scale-x-0 after:bg-current/15 after:transition-transform after:duration-1000 after:ease-glide motion-reduce:before:transition-none motion-reduce:after:transition-none xl:grid-cols-[minmax(100px,1fr)_auto_minmax(100px,1fr)] hover:before:scale-x-100 hover:after:scale-x-100">
                    <div class="hidden gap-2 items-start xl:pointer-fine:flex" aria-hidden="true">
                        {thumbnails(row)}
                    </div>
                    <p class="font-light font-display motion-reduce:group-hover/row:underline">
                        {row.title.clone()}
                        <sup class="ml-1 font-sans align-top text-editorial">{numeral}</sup>
                    </p>
                    <a
                        href=row.href.clone()
                        class="flex absolute inset-0 z-10 justify-end items-center focus-ring group/link"
                    >
                        <span class="sr-only">{row.title.clone()}</span>
                        <span
                            class="hidden invisible italic opacity-0 -translate-y-5 transition-[opacity,translate,visibility] duration-[250ms,750ms,250ms] ease-glide text-editorial motion-reduce:transition-none lg:pointer-fine:inline group-hover/link:visible group-hover/link:opacity-50 group-hover/link:translate-y-0"
                            aria-hidden="true"
                        >
                            {format!("View {}", row.title)}
                        </span>
                    </a>
                </li>
            }
        })
        .collect_view();
    view! { <ol class="text-display">{items}</ol> }.into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_chapters_in_roman_numerals() {
        assert_eq!(roman_numeral(1), "I");
        assert_eq!(roman_numeral(4), "IV");
        assert_eq!(roman_numeral(9), "IX");
        assert_eq!(roman_numeral(14), "XIV");
        assert_eq!(roman_numeral(25), "XXV");
        assert_eq!(roman_numeral(1999), "MCMXCIX");
    }

    #[test]
    fn has_no_numeral_for_zero() {
        assert_eq!(roman_numeral(0), "");
    }
}
