//! `check-design`: the stack's look, held in place.
//!
//! The copies of the umbrella's design files carry a stamp and are never edited;
//! ems's own stylesheets name tokens, never a raw colour, a Tailwind palette
//! colour, a duration or a font size;
//! nothing loads from another host; and every accessible name in the portal
//! comes from its catalogue. Each of these fails silently in a browser: Tailwind
//! drops an unknown class, a hard-coded colour misses dark mode, a remote font
//! is a request a box without WAN never answers.

use std::path::{Path, PathBuf};

use anyhow::{Result, bail};

/// The copied files, by the name the umbrella's `design/` gives them.
const COPIES: &[(&str, &str)] = &[
    ("crates/ems-service/assets/stack.css", "stack.css"),
    ("crates/ems-service/assets/icons.svg", "icons.svg"),
    ("web/portal/src/stack.css", "stack.css"),
    ("web/portal/src/Icon.tsx", "Icon.tsx"),
];

/// The one stylesheet that may hold a raw colour: the platform's tokens.
const TOKENS: &str = "crates/ems-service/assets/ems.css";

/// Built output, checked through its sources.
const BUILT: &[&str] = &["services/fleetd/src/api/assets/desk.css"];

pub fn check_design(root: &Path) -> Result<()> {
    let mut problems = Vec::new();
    let umbrella = root.join("../open-utility-stack/design");
    let mut stamps = Vec::new();
    for (path, name) in COPIES {
        let Ok(text) = std::fs::read_to_string(root.join(path)) else {
            problems.push(format!(
                "{path}: missing; copy design/{name} from the umbrella"
            ));
            continue;
        };
        if let Some(s) = stamp(&text, name) {
            stamps.push((path, s));
        }
        let source = std::fs::read_to_string(umbrella.join(name)).ok();
        problems.extend(copy_problems(path, name, &text, source.as_deref()));
    }
    if let Some((_, first)) = stamps.first()
        && let Some((path, other)) = stamps.iter().find(|(_, s)| s != first)
    {
        problems.push(format!(
            "{path}: stamp {other}, the other copies {first}; copy all of them from one build"
        ));
    }

    for path in own_files(root, &["css"])? {
        let rel = relative(root, &path);
        if COPIES.iter().any(|(p, _)| *p == rel) || BUILT.contains(&rel.as_str()) || rel == TOKENS {
            continue;
        }
        let text = std::fs::read_to_string(&path)?;
        problems.extend(
            css_problems(&text)
                .into_iter()
                .map(|p| format!("{rel}: {p}")),
        );
    }
    for path in own_files(root, &["ts", "tsx"])? {
        let rel = relative(root, &path);
        if COPIES.iter().any(|(p, _)| *p == rel) {
            continue;
        }
        let text = std::fs::read_to_string(&path)?;
        problems.extend(
            script_problems(&text)
                .into_iter()
                .map(|p| format!("{rel}: {p}")),
        );
    }

    if problems.is_empty() {
        println!(
            "check-design: {} copies at stamp {}, every own stylesheet on tokens",
            COPIES.len(),
            stamps.first().map_or("?", |(_, s)| s.as_str())
        );
        return Ok(());
    }
    eprintln!("check-design: the pages leave the stack's look:");
    for p in &problems {
        eprintln!("  {p}");
    }
    bail!("{} design problem(s)", problems.len())
}

/// What is wrong with one copy: no stamp, a byte apart from the umbrella's
/// file beside it (`None` where the umbrella is not checked out), or a remote
/// load.
fn copy_problems(path: &str, name: &str, text: &str, umbrella: Option<&str>) -> Vec<String> {
    let mut problems = Vec::new();
    if stamp(text, name).is_none() {
        problems.push(format!(
            "{path}: no `{name} <hash>:` stamp on its first line"
        ));
    }
    if umbrella.is_some_and(|source| source != text) {
        problems.push(format!(
            "{path}: differs from the umbrella's design/{name}; copy it again, unchanged"
        ));
    }
    problems.extend(
        remote_loads(text)
            .into_iter()
            .map(|l| format!("{path}: loads {l}")),
    );
    problems
}

/// The hash in `<name> <hash>:` on the first line.
fn stamp(text: &str, name: &str) -> Option<String> {
    let first = text.lines().next()?;
    let after = first.split_once(&format!("{name} "))?.1;
    let hash: String = after.chars().take_while(char::is_ascii_hexdigit).collect();
    (hash.len() >= 8 && after[hash.len()..].starts_with(':')).then_some(hash)
}

/// `@import` or `url()` of another host.
fn remote_loads(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for marker in ["url(", "@import"] {
        for (at, _) in text.match_indices(marker) {
            let rest = text[at + marker.len()..].trim_start_matches([' ', '"', '\'', '(']);
            if rest.starts_with("http:") || rest.starts_with("https:") || rest.starts_with("//") {
                found.push(
                    rest.chars()
                        .take_while(|c| !matches!(c, ')' | '"' | '\'' | ';'))
                        .collect(),
                );
            }
        }
    }
    found
}

/// Raw colours, durations and font sizes in one stylesheet's declarations.
fn css_problems(text: &str) -> Vec<String> {
    let mut problems = remote_loads(text)
        .into_iter()
        .map(|l| format!("loads {l}"))
        .collect::<Vec<_>>();
    let text = strip_comments(text);
    problems.extend(palette_utilities(&text).into_iter().map(|u| {
        format!("`{u}` is a fixed palette colour that ignores dark mode; use a token utility")
    }));
    for declaration in text.split(['{', '}', ';']) {
        let Some((property, value)) = declaration.split_once(':') else {
            continue;
        };
        let property = property.trim();
        let value = value.trim();
        if property.starts_with("--") && property.len() > 2 && !property.contains(' ') {
            // A page's alias for a token is a declaration of its own; its value is still checked.
        } else if !property.chars().all(|c| c.is_ascii_lowercase() || c == '-') {
            continue; // a selector such as `a:hover`, not a declaration
        }
        if let Some(raw) = raw_colour(value) {
            problems.push(format!(
                "`{property}: {value}` writes the colour {raw}; name a token"
            ));
        }
        if (property.starts_with("transition") || property.starts_with("animation"))
            && let Some(raw) = units(value).find(|u| u.ends_with("ms") || u.ends_with('s'))
        {
            problems.push(format!(
                "`{property}: {value}` writes the duration {raw}; use --dur-fade or --dur-move"
            ));
        }
        if (property == "font" || property == "font-size")
            && let Some(raw) =
                units(value).find(|u| u.ends_with("px") || u.ends_with("pt") || u.ends_with("rem"))
        {
            problems.push(format!(
                "`{property}: {value}` sets {raw} off the type ramp; use a --text-* token"
            ));
        }
    }
    problems
}

/// Hard-coded colours and accessible names in a portal script.
fn script_problems(text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    for (n, line) in text.lines().enumerate() {
        for quote in ['"', '\''] {
            for part in line.split(quote).skip(1).step_by(2) {
                if let Some(raw) = raw_colour(part) {
                    problems.push(format!("line {}: the colour {raw}; read a token", n + 1));
                }
            }
        }
        for u in palette_utilities(line) {
            problems.push(format!(
                "line {}: `{u}` is a fixed palette colour; use a token utility",
                n + 1
            ));
        }
        let literal = ["aria-label=\"", "aria-label='"].iter().any(|attr| {
            line.match_indices(attr)
                .any(|(at, _)| !line[at + attr.len()..].starts_with("${"))
        });
        if literal {
            problems.push(format!(
                "line {}: an aria-label written in place; take it from the catalogue",
                n + 1
            ));
        }
    }
    problems
}

/// Tailwind's own palette (`text-emerald-900`, `hover:bg-white`): a colour that
/// stays the same in dark mode and more contrast, which a token never does.
fn palette_utilities(text: &str) -> Vec<String> {
    const PROPERTIES: &[&str] = &[
        "text",
        "bg",
        "border",
        "border-t",
        "border-r",
        "border-b",
        "border-l",
        "border-x",
        "border-y",
        "fill",
        "stroke",
        "ring",
        "ring-offset",
        "outline",
        "decoration",
        "divide",
        "accent",
        "caret",
        "shadow",
        "placeholder",
        "from",
        "via",
        "to",
    ];
    const PALETTE: &[&str] = &[
        "slate", "gray", "zinc", "neutral", "stone", "red", "orange", "amber", "yellow", "lime",
        "green", "emerald", "teal", "cyan", "sky", "blue", "indigo", "violet", "purple", "fuchsia",
        "pink", "rose",
    ];
    let word = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | ':' | '/' | '!');
    text.split(|c: char| !word(c))
        .filter(|w| {
            let utility = w.rsplit(':').next().unwrap_or(w).trim_start_matches('!');
            let colour = utility.split('/').next().unwrap_or(utility);
            PROPERTIES.iter().any(|property| {
                let Some(rest) = colour
                    .strip_prefix(property)
                    .and_then(|r| r.strip_prefix('-'))
                else {
                    return false;
                };
                matches!(rest, "black" | "white")
                    || rest.split_once('-').is_some_and(|(hue, shade)| {
                        PALETTE.contains(&hue)
                            && !shade.is_empty()
                            && shade.chars().all(|c| c.is_ascii_digit())
                    })
            })
        })
        .map(str::to_owned)
        .collect()
}

fn raw_colour(value: &str) -> Option<String> {
    for function in ["rgb(", "rgba(", "hsl(", "hsla(", "oklch(", "lab("] {
        if value.contains(function) {
            return Some(function.trim_end_matches('(').to_owned());
        }
    }
    let bytes = value.as_bytes();
    for (at, _) in value.match_indices('#') {
        let hex: String = value[at + 1..]
            .chars()
            .take_while(char::is_ascii_hexdigit)
            .collect();
        let next = bytes.get(at + 1 + hex.len()).copied();
        let ends = next.is_none_or(|b| !(b.is_ascii_alphanumeric() || b == b'-' || b == b'_'));
        if matches!(hex.len(), 3 | 4 | 6 | 8) && ends {
            return Some(format!("#{hex}"));
        }
    }
    None
}

/// Every number with a unit outside `var(...)`, such as `12px` or `.2s`.
fn units(value: &str) -> impl Iterator<Item = &str> {
    value
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '-'))
        .filter(|t| {
            t.starts_with(|c: char| c.is_ascii_digit() || c == '.')
                && t.ends_with(|c: char| c.is_ascii_alphabetic())
        })
}

fn strip_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        rest = rest[start..]
            .find("*/")
            .map_or("", |end| &rest[start + end + 2..]);
    }
    out.push_str(rest);
    out
}

fn own_files(root: &Path, extensions: &[&str]) -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    for dir in ["services", "crates", "web/portal/src", "web/portal/desk"] {
        walk(&root.join(dir), extensions, &mut found)?;
    }
    found.sort();
    Ok(found)
}

fn walk(dir: &Path, extensions: &[&str], found: &mut Vec<PathBuf>) -> Result<()> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(());
    };
    for entry in entries {
        let path = entry?.path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if path.is_dir() {
            if !matches!(name, "node_modules" | "target" | "dist" | "fixtures") {
                walk(&path, extensions, found)?;
            }
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| extensions.contains(&e))
        {
            found.push(path);
        }
    }
    Ok(())
}

fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copy_without_its_stamp_is_named() {
        assert_eq!(
            stamp("/* stack.css 31dab65b844a: generated */", "stack.css").as_deref(),
            Some("31dab65b844a")
        );
        assert_eq!(stamp("/* edited by hand */", "stack.css"), None);
    }

    #[test]
    fn a_remote_import_is_found() {
        assert_eq!(
            remote_loads(
                r#"@import url("https://fonts.example/x.css"); a{background:url(/local.png)}"#
            ),
            ["https://fonts.example/x.css"]
        );
        assert!(remote_loads("@import \"./stack.css\";").is_empty());
    }

    #[test]
    fn raw_colours_durations_and_sizes_fail_and_tokens_pass() {
        let bad = css_problems(
            ".a{color:#fff;transition:opacity .2s;font:600 15px/1 var(--sans)}.b{background:rgba(0,0,0,.2)}",
        );
        assert_eq!(bad.len(), 4, "{bad:#?}");
        let good = css_problems(
            "/* #fff in a comment */ .a{color:var(--text);transition:opacity var(--dur-fade);\
             font:600 var(--text-title3)/1 var(--font-sans);font-size:.8em;margin:4px}a:hover{color:var(--accent)}#id{x:y}",
        );
        assert!(good.is_empty(), "{good:#?}");
    }

    #[test]
    fn a_palette_utility_fails_and_a_token_utility_passes() {
        let bad = css_problems(".a{@apply bg-emerald-950 text-lime-200 border-t-amber-600}");
        assert_eq!(bad.len(), 3, "{bad:#?}");
        let found = script_problems(r#"<b className="hover:bg-white/50 text-text-2" />"#);
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(
            css_problems(".home-banner{@apply bg-surface text-accent border-t-soon}").is_empty()
        );
    }

    #[test]
    fn a_changed_byte_is_a_different_copy() {
        // Same stamp, one byte apart: the stamp alone would let it through.
        let umbrella = "/* stack.css 31dab65b844a: x */\n:root{}";
        let copy = "/* stack.css 31dab65b844a: x */\n:root{ }";
        let path = "crates/ems-service/assets/stack.css";
        assert!(copy_problems(path, "stack.css", umbrella, Some(umbrella)).is_empty());
        assert!(
            copy_problems(path, "stack.css", copy, None).is_empty(),
            "no umbrella beside"
        );
        let found = copy_problems(path, "stack.css", copy, Some(umbrella));
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(
            found[0].starts_with(path) && found[0].contains("differs"),
            "{}",
            found[0]
        );
    }

    #[test]
    fn a_script_colour_and_a_literal_label_are_named() {
        let found = script_problems(
            "fill=\"#164d39\"\n<input aria-label=\"Next day\" />\nconst id = \"#zeitpunkt\";",
        );
        assert_eq!(found.len(), 2, "{found:#?}");
    }
}
