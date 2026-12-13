"""Write site/static/llms.txt from the pages' front matter.

Every indexable page is listed with its title and description, English first
and then German, so the file stays in step with the site (check_site.py fails
when a page is missing from it).
"""

import sys
import tomllib
from pathlib import Path

SITE = Path(__file__).resolve().parents[1] / "site"
CONTENT = SITE / "content"

HEADER = """# ems

> {description}

ems is experimental (pre-1.0), written in Rust and licensed MIT OR Apache-2.0. The order of authority is fixed: guard (grid limits, fuses), arbiter, planner. No AI model sets a device, a limit or a schedule. EEBUS is tested against simulated peers and evcc, and is not certified.
"""

LANGUAGES = {
    "en": {"home": "Home page and FAQ", "home_note": "What ems does, with browser simulators",
           "docs": "All guides", "sims": "Simulators", "prefix": ""},
    "de": {"home": "Startseite und FAQ (Deutsch)", "home_note": "Was ems macht, mit Simulatoren im Browser",
           "docs": "Alle Anleitungen", "sims": "Simulatoren", "prefix": "de/"},
}

SOURCE = """## Source

- [Repository](https://github.com/hupe1980/ems): Code, example configurations and changelog
- [Event schemas](https://github.com/hupe1980/ems/tree/main/schemas/events): JSON Schema of every CloudEvents type
"""


def front(path):
    text = path.read_text()
    return tomllib.loads(text.split("+++")[1])


def variant(stem, lang):
    return f"{stem}.md" if lang == "en" else f"{stem}.{lang}.md"


def render():
    config = tomllib.loads((SITE / "config.toml").read_text())
    base = config["base_url"].rstrip("/") + "/"
    groups = config["extra"]["doc_groups"]
    out = [HEADER.format(description=config["description"])]
    for lang, words in LANGUAGES.items():
        root = base + words["prefix"]
        home = CONTENT / variant("_index", lang)
        docs = CONTENT / "docs" / variant("_index", lang)
        if not home.exists():
            continue
        heading = "" if lang == "en" else "\n## Deutsch\n"
        out.append(heading)
        out.append(f"- [{words['home']}]({root}): {words['home_note']}")
        out.append(f"- [{words['docs']}]({root}docs/): {front(docs)['description']}")
        pages = []
        for path in sorted((CONTENT / "docs").glob("*.md")):
            name = path.name
            if name.startswith("_index"):
                continue
            parts = name.split(".")
            if (lang == "en" and len(parts) != 2) or (lang != "en" and parts[1:] != [lang, "md"]):
                continue
            meta = front(path)
            pages.append((meta.get("weight", 0), parts[0], meta))
        pages.sort()
        translations = config["languages"].get(lang, {}).get("translations", {}) if lang != "en" else config.get("translations", {})
        for group in groups:
            listed = [(slug, meta) for _, slug, meta in pages if meta.get("extra", {}).get("group") == group]
            if not listed:
                continue
            out.append(f"\n### {translations.get(group, group)}\n" if lang != "en" else f"\n## {group}\n")
            for slug, meta in listed:
                out.append(f"- [{meta['title']}]({root}docs/{slug}/): {meta['description']}")
        sims = [p for p in ("solar-charging", "peak-challenge") if (CONTENT / variant(p, lang)).exists()]
        out.append(f"\n{'###' if lang != 'en' else '##'} {words['sims']}\n")
        for slug in sims:
            meta = front(CONTENT / variant(slug, lang))
            out.append(f"- [{meta['title']}]({root}{slug}/): {meta['description']}")
        if lang == "en":
            out.append("")
            out.append(SOURCE.rstrip())
    return "\n".join(out).replace("\n\n\n", "\n\n") + "\n"


if __name__ == "__main__":
    target = SITE / "static" / "llms.txt"
    text = render()
    if "--check" in sys.argv:
        if target.read_text() != text:
            raise SystemExit("site/static/llms.txt is stale: run python3 xtask/llms_txt.py")
        print("llms.txt is current")
    else:
        target.write_text(text)
