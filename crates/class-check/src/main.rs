use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use regex::{Captures, Regex};
use walkdir::WalkDir;

const MARKER_CLASSES: [&str; 4] = [
    "menu-item",
    "line-shown",
    "line-calculated",
    "line-overridden",
];
const RUST_EXTENSION: &str = "rs";
const HEXADECIMAL_RADIX: u32 = 16;

struct Patterns {
    class_attribute: Regex,
    class_constant: Regex,
    class_function: Regex,
    icon_call: Regex,
    string_literal: Regex,
    format_placeholder: Regex,
    css_class_selector: Regex,
    css_hex_escape: Regex,
    css_escape: Regex,
}

impl Patterns {
    fn new() -> Result<Self, regex::Error> {
        Ok(Self {
            class_attribute: Regex::new(r#"class=(?:format!\(\s*)?"((?:[^"\\]|\\.)*)""#)?,
            class_constant: Regex::new(
                r#"const [A-Z0-9_]*CLASS[A-Z0-9_]*: &str =\s*"((?:[^"\\]|\\.)*)""#,
            )?,
            class_function: Regex::new(r"fn (?:[a-z0-9_]*_)?class\b")?,
            icon_call: Regex::new(r"icons::(?:icon|spinner)\(")?,
            string_literal: Regex::new(r#""((?:[^"\\]|\\.)*)""#)?,
            format_placeholder: Regex::new(r"\{[^{}]*\}")?,
            css_class_selector: Regex::new(r"\.((?:\\[0-9a-fA-F]{1,6} ?|\\.|[a-zA-Z0-9_-])+)")?,
            css_hex_escape: Regex::new(r"\\([0-9a-fA-F]{1,6}) ?")?,
            css_escape: Regex::new(r"\\(.)")?,
        })
    }

    fn unescaped(&self, selector: &str) -> String {
        let hex_decoded = self
            .css_hex_escape
            .replace_all(selector, |captures: &Captures<'_>| {
                u32::from_str_radix(&captures[1], HEXADECIMAL_RADIX)
                    .ok()
                    .and_then(char::from_u32)
                    .map_or_else(String::new, String::from)
            });
        self.css_escape.replace_all(&hex_decoded, "$1").into_owned()
    }

    fn generated_classes(&self, stylesheet: &str) -> BTreeSet<String> {
        self.css_class_selector
            .captures_iter(stylesheet)
            .map(|captures| self.unescaped(&captures[1]))
            .collect()
    }

    fn class_function_bodies<'source>(&self, source: &'source str) -> Vec<&'source str> {
        self.class_function
            .find_iter(source)
            .filter_map(|found| braced_body(source.get(found.end()..)?))
            .collect()
    }

    fn icon_call_arguments<'source>(&self, source: &'source str) -> Vec<&'source str> {
        self.icon_call
            .find_iter(source)
            .filter_map(|found| {
                let opening = found.end().checked_sub(1)?;
                enclosed(source.get(opening..)?, '(', ')')
            })
            .collect()
    }

    fn class_lists(&self, source: &str) -> Vec<String> {
        let attributes = self
            .class_attribute
            .captures_iter(source)
            .map(|captures| captures[1].to_owned());
        let constants = self
            .class_constant
            .captures_iter(source)
            .map(|captures| captures[1].to_owned());
        let function_literals = self
            .class_function_bodies(source)
            .into_iter()
            .chain(self.icon_call_arguments(source))
            .flat_map(|body| {
                self.string_literal
                    .captures_iter(body)
                    .map(|captures| captures[1].to_owned())
            });
        attributes
            .chain(constants)
            .chain(function_literals)
            .collect()
    }

    fn classes_in(&self, list: &str) -> Vec<String> {
        self.format_placeholder
            .replace_all(list, " ")
            .split_whitespace()
            .map(str::to_owned)
            .collect()
    }

    fn classes_used_in(&self, source: &str) -> Vec<String> {
        self.class_lists(source)
            .iter()
            .flat_map(|list| self.classes_in(list))
            .collect()
    }
}

fn braced_body(after_name: &str) -> Option<&str> {
    let opening = after_name.find('{')?;
    enclosed(after_name.get(opening..)?, '{', '}')
}

fn enclosed(body: &str, open: char, close: char) -> Option<&str> {
    let mut depth: usize = 0;
    for (offset, character) in body.char_indices() {
        match character {
            character if character == open => depth = depth.saturating_add(1),
            character if character == close => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return body.get(..=offset);
                }
            }
            _ => {}
        }
    }
    None
}

fn rust_files(source_root: &Path) -> Vec<PathBuf> {
    WalkDir::new(source_root)
        .into_iter()
        .filter_map(Result::ok)
        .map(walkdir::DirEntry::into_path)
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == RUST_EXTENSION)
        })
        .collect()
}

fn unknown_classes(
    patterns: &Patterns,
    generated: &BTreeSet<String>,
    source_roots: impl Iterator<Item = String>,
) -> BTreeSet<(String, String)> {
    source_roots
        .flat_map(|root| rust_files(Path::new(&root)))
        .filter_map(|file| {
            let source = fs::read_to_string(&file).ok()?;
            let shown = file.display().to_string();
            Some(
                patterns
                    .classes_used_in(&source)
                    .into_iter()
                    .map(move |class| (shown.clone(), class)),
            )
        })
        .flatten()
        .filter(|(_, class)| {
            !generated.contains(class) && !MARKER_CLASSES.contains(&class.as_str())
        })
        .collect()
}

fn main() -> ExitCode {
    let mut arguments = std::env::args().skip(1);
    let Some(stylesheet_path) = arguments.next() else {
        eprintln!("usage: class-check <compiled stylesheet> <source directory>...");
        return ExitCode::FAILURE;
    };
    let Ok(stylesheet) = fs::read_to_string(&stylesheet_path) else {
        eprintln!("could not read {stylesheet_path}");
        return ExitCode::FAILURE;
    };
    let patterns = match Patterns::new() {
        Ok(patterns) => patterns,
        Err(error) => {
            eprintln!("a class pattern did not compile: {error}");
            return ExitCode::FAILURE;
        }
    };
    let generated = patterns.generated_classes(&stylesheet);
    let unknown = unknown_classes(&patterns, &generated, arguments);
    for (file, class) in &unknown {
        println!("{file}: {class} produces no CSS");
    }
    if unknown.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::Patterns;

    #[test]
    fn reads_escaped_selectors_back_to_class_names() {
        let patterns = Patterns::new().unwrap();
        let generated = patterns.generated_classes(
            r".hover\:bg-gray-50:hover{} .max-w-\[calc\(100vw-1rem\)\]{} .\32 xl\:p-4{}",
        );
        assert!(generated.contains("hover:bg-gray-50"));
        assert!(generated.contains("max-w-[calc(100vw-1rem)]"));
        assert!(generated.contains("2xl:p-4"));
    }

    #[test]
    fn finds_classes_in_attributes_constants_and_class_functions() {
        let patterns = Patterns::new().unwrap();
        let source = r#"
            const ROW_CLASS: &str = "px-4 py-2";
            fn tab_class(selected: bool) -> &'static str { if selected { "text-accent-700" } else { "text-gray-500" } }
            view! { <div class="flex gap-2" class=format!("{ROW_CLASS} w-fullmax-w-full")></div> }
            {icons::icon(glyph, "mt-px size-3.5 shrnk-0")} "Searching"
        "#;
        let classes = patterns.classes_used_in(source);
        for expected in [
            "px-4",
            "text-accent-700",
            "text-gray-500",
            "flex",
            "w-fullmax-w-full",
        ] {
            assert!(
                classes.iter().any(|class| class == expected),
                "missing {expected}"
            );
        }
        assert!(!classes.iter().any(|class| class.contains("Searching")));
    }
}
