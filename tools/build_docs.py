"""Build self-contained documentation pages and a local search index."""
import argparse
import html
import json
from pathlib import Path
import re
import markdown

ROOT = Path(__file__).resolve().parents[1]
GUIDE = ROOT / "docs/guide"
SITE = ROOT / "site"
REPO = "https://github.com/PAMF2/kinetheorix"
PAGES = json.loads((GUIDE / "navigation.json").read_text(encoding="utf-8"))
GROUPS = list(dict.fromkeys(row[0] for row in PAGES))
EXAMPLES = {
    "Mechanics": {"spring": "derive", "mechanics": "prove", "noether_rotation": "derive",
                  "coupled_energy": "derive", "projectile": "simulate air.txt"},
    "Waves and quantum systems": {"wave_ring": "simulate wave_ring.txt", "quantum": "prove",
                                 "precession": "derive", "rotating_tensor": "derive"},
    "Nonlinear transport": {"fput_current": "derive", "fput_witness": "prove"},
    "Experiments": {"pendulum": "check", "michelson": "experiment morley.csv"},
}


def examples():
    rows = []
    for group, cases in EXAMPLES.items():
        if rows:
            rows.append(f"\n## {group}\n")
        rows.extend(["| Source | Command |", "|---|---|"])
        for name, command in cases.items():
            path = f"examples/{name}.phy"
            mode, _, arg = command.partition(" ")
            suffix = ""
            if arg:
                folder = "data" if arg.endswith(".csv") else "scenarios"
                suffix = f" {folder}/{arg}"
            rows.append(f"| [{name}]({REPO}/blob/main/{path}) | "
                        f"`cargo run -- {mode} {path}{suffix}` |")
    return "\n".join(rows)


def include(match):
    name = match.group(1)
    path = (ROOT / name).resolve()
    if not path.is_relative_to(ROOT) or path.suffix not in {".phy", ".txt"}:
        raise ValueError(name)
    source = path.read_text(encoding="utf-8").strip()
    return f"[{name}]({REPO}/blob/main/{name})\n\n```{path.suffix[1:]}\n{source}\n```"


def navigation(slug):
    result = []
    for group in GROUPS:
        result.append(f"<h3>{group}</h3>")
        for section, key, label, _ in PAGES:
            if section == group:
                active = ' aria-current="page"' if key == slug else ""
                result.append(f'<a href="{key}.html"{active}>{label}</a>')
    return "\n".join(result)


def pager(i):
    def neighbor(n, label):
        if not 0 <= n < len(PAGES):
            return "<span></span>"
        _, slug, title, _ = PAGES[n]
        return f'<a href="{slug}.html"><span>{label}</span>{title}</a>'
    return neighbor(i - 1, "← Previous") + neighbor(i + 1, "Next →")


def text(markup):
    return " ".join(html.unescape(re.sub("<[^>]*>", " ", markup)).split())


def build():
    files, index = {}, []
    links = ["# Kinetheorix documentation", "", "> A physics language with Lean verification.", ""]
    for i, (section, slug, title, intro) in enumerate(PAGES):
        raw = (GUIDE / f"{slug}.md").read_text(encoding="utf-8")
        raw = raw.replace("{{examples-index}}", examples())
        raw = re.sub(r"\{\{([^}]+)\}\}", include, raw)
        md = markdown.Markdown(extensions=["fenced_code", "tables", "toc"])
        body = md.convert(raw)
        toc = "".join(f'<a href="#{h["id"]}">{h["name"]}</a>' for h in md.toc_tokens)
        body = body.replace("<table>", '<div class="table-scroll"><table>').replace("</table>", "</table></div>")
        for block in re.split(r'(?=<h2 id=")', body):
            h = re.match(r'<h2 id="([^"]+)">(.+?)</h2>', block)
            if h:
                index.append([title, text(h[2]), f"{slug}.html#{h[1]}", text(block)])
        links.append(f"- [{title}]({slug}.md): {intro}")
        files[f"{slug}.md"] = f"# {title}\n\n{intro}\n\n{raw}"
        files[f"{slug}.html"] = f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title} · Kinetheorix Docs</title>
<meta name="description" content="{html.escape(intro)}">
<link rel="stylesheet" href="docs.css">
<script defer src="search-index.js"></script><script defer src="docs.js"></script>
</head>
<body>
<a class="skip" href="#content">Skip to content</a>
<header>
<div class="row">
<a class="logo" href="index.html"><i>✳</i> Kinetheorix <span>Docs</span></a>
<button id="search" aria-haspopup="dialog"><span>⌕ &nbsp; Search docs</span><kbd>Ctrl K</kbd></button>
<a class="github" href="{REPO}">GitHub ↗</a>
<button id="theme" aria-label="Toggle color theme">◐</button>
<button id="menu" aria-expanded="false" aria-controls="topics">Topics ☰</button>
</div>
<nav aria-label="Sections">
<a href="learn.html" class="{'active' if section != 'Reference' else ''}">Documentation</a>
<a href="reference.html" class="{'active' if section == 'Reference' else ''}">Reference</a>
<a href="examples.html">Examples</a><a href="challenges.html">Challenges</a>
</nav>
</header>
<div class="layout">
<aside id="topics" aria-label="Documentation topics">{navigation(slug)}</aside>
<main id="content">
<div class="crumb"><a href="learn.html">Docs</a> / {section}
<a class="md" href="{slug}.md" download>↓ Markdown</a></div>
<h1>{title}</h1><p class="lead">{intro}</p>
<details class="mobile-toc"><summary>On this page</summary>{toc}</details>
{body}
<div class="edit"><a href="{REPO}/edit/main/docs/guide/{slug}.md">Edit this page ↗</a>
<a href="{REPO}/issues/new?title=Docs%20-%20{slug}">Report an issue ↗</a></div>
<div class="pager">{pager(i)}</div>
</main>
<aside class="outline"><h3>On this page</h3>{toc}<hr><a href="submit.html">Propose a challenge ↗</a></aside>
</div>
<dialog aria-label="Search documentation"><div class="query"><input type="search" placeholder="Search guides, commands and examples" aria-label="Search documentation"><button id="close">Esc</button></div><div id="results"></div></dialog>
</body></html>"""
    files["llms.txt"] = "\n".join(links)
    files["search-index.js"] = "const sections = " + json.dumps(index) + ";"
    return {name: value.rstrip() + "\n" for name, value in files.items()}


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    for name, content in build().items():
        target = SITE / name
        if args.check:
            if not target.exists() or target.read_text(encoding="utf-8") != content:
                raise SystemExit(f"Stale documentation: {name}. Run python tools/build_docs.py")
        else:
            target.write_text(content, encoding="utf-8")
