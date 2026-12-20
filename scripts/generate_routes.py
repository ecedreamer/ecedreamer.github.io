#!/usr/bin/env python3
"""Generate real static HTML pages for every route in the Dioxus web build.

GitHub Pages only serves files that exist. Without these files, deep links like
/experience or /writings/<slug> fall back to 404.html with an HTTP 404 status,
which search engines treat as "Not found". This script copies the built
index.html into each route directory with route-specific <title>, description,
canonical URL, Open Graph / Twitter tags and JSON-LD:

    experience/index.html
    writings/index.html
    writings/<slug>/index.html

It also writes sitemap.xml, robots.txt and a noindex 404.html.

Usage (after `dx build --release --platform web`):
    python3 scripts/generate_routes.py target/dx/dipak-niroula-portfolio/release/web/public
"""

from __future__ import annotations

import html
import json
import re
import sys
import xml.sax.saxutils as xml_escape
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_SITE = "https://dipakniroula.com.np"
AUTHOR = "Dipak Niroula"


# ---------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------


def slugify(text: str) -> str:
    slug = ""
    pending_dash = False
    for ch in text:
        if ch.isalnum() and ch.isascii():
            if pending_dash and slug:
                slug += "-"
            pending_dash = False
            slug += ch.lower()
        else:
            pending_dash = True
    return slug


def unquote(value: str) -> str:
    value = value.strip()
    if len(value) >= 2 and value[0] == value[-1] and value[0] in ("'", '"'):
        return value[1:-1]
    return value


def parse_front_matter(raw: str) -> tuple[dict[str, str], str]:
    raw = raw.lstrip("\ufeff").replace("\r\n", "\n")
    if not raw.startswith("---\n"):
        raise ValueError("missing front matter")
    rest = raw[4:]
    end = rest.find("\n---")
    if end == -1:
        raise ValueError("unterminated front matter")
    front = rest[:end]
    body = rest[end + 4 :].lstrip("\n")
    meta: dict[str, str] = {}
    for line in front.splitlines():
        line = line.strip()
        if not line or line.startswith("#") or ":" not in line:
            continue
        key, value = line.split(":", 1)
        meta[key.strip().lower()] = unquote(value)
    return meta, body


def esc(value: str) -> str:
    return html.escape(value, quote=True)


def sub_once(pattern: str, replacement: str, text: str, label: str) -> str:
    result, count = re.subn(pattern, lambda _: replacement, text, count=1, flags=re.S)
    if count != 1:
        raise RuntimeError(f"template changed: expected to find {label}")
    return result


def set_meta(page: str, attr: str, key: str, value: str, *, insert: bool = False) -> str:
    """Replace <meta {attr}="{key}" content="..."> (single or multi-line)."""
    pattern = (
        r'<meta\s+' + re.escape(attr) + r'="' + re.escape(key) + r'"\s+content="[^"]*"\s*/?>'
    )
    tag = f'<meta {attr}="{esc(key)}" content="{esc(value)}" />'
    result, count = re.subn(pattern, lambda _: tag, page, count=1, flags=re.S)
    if count == 1:
        return result
    if insert:
        return page.replace("</head>", f"    {tag}\n  </head>", 1)
    raise RuntimeError(f"template changed: expected <meta {attr}=\"{key}\">")


def remove_tag(page: str, pattern: str) -> str:
    result, count = re.subn(pattern, "", page, count=1, flags=re.S)
    if count != 1:
        raise RuntimeError(f"template changed: expected to remove {pattern}")
    return result


def load_posts() -> list[dict[str, str]]:
    posts: list[dict[str, str]] = []
    writings_dir = ROOT / "writings"
    if not writings_dir.is_dir():
        return posts
    for path in sorted(writings_dir.glob("*.md")):
        if path.name.lower() == "readme.md" or path.name.startswith("_"):
            continue
        meta, body = parse_front_matter(path.read_text(encoding="utf-8"))
        if meta.get("draft", "").lower() in ("true", "yes", "1"):
            continue
        title = meta.get("title", "").strip()
        date = meta.get("date", "").strip()
        if not title or not date:
            raise ValueError(f"{path}: front matter needs title and date")
        slug = slugify(meta.get("slug") or path.stem)
        image_match = re.search(r"!\[[^\]]*\]\((/[^)\s]+)", body)
        posts.append(
            {
                "slug": slug,
                "title": title,
                "date": date,
                "summary": meta.get("summary", "").strip(),
                "image": image_match.group(1) if image_match else "/og-image.png",
            }
        )
    posts.sort(key=lambda post: post["date"], reverse=True)
    return posts


# ---------------------------------------------------------------------------
# Page builder
# ---------------------------------------------------------------------------


def build_page(
    template: str,
    *,
    title: str,
    description: str,
    canonical_path: str,
    image_path: str = "/og-image.png",
    image_alt: str | None = None,
    og_type: str = "website",
    published_time: str | None = None,
    json_ld: dict | None = None,
) -> str:
    canonical = SITE + canonical_path
    image = image_path if image_path.startswith("http") else SITE + image_path

    page = sub_once(r"<title>.*?</title>", f"<title>{esc(title)}</title>", template, "<title>")
    page = set_meta(page, "name", "description", description)
    page = sub_once(
        r'<link rel="canonical" href="[^"]*"\s*/?>',
        f'<link rel="canonical" href="{esc(canonical)}" />',
        page,
        "canonical link",
    )
    page = set_meta(page, "property", "og:type", og_type)
    page = set_meta(page, "property", "og:title", title)
    page = set_meta(page, "property", "og:description", description)
    page = set_meta(page, "property", "og:url", canonical)
    page = set_meta(page, "property", "og:image", image)
    page = set_meta(page, "property", "og:image:alt", image_alt or title)
    page = set_meta(page, "name", "twitter:title", title)
    page = set_meta(page, "name", "twitter:description", description)
    page = set_meta(page, "name", "twitter:image", image)

    extra = ""
    if published_time:
        extra += f'    <meta property="article:published_time" content="{esc(published_time)}" />\n'
    if json_ld is not None:
        payload = json.dumps(json_ld, ensure_ascii=False, indent=2).replace("</", "<\\/")
        extra += f'    <script type="application/ld+json">\n{payload}\n    </script>\n'
    if extra:
        page = sub_once(r"</head>", extra + "  </head>", page, "</head>")
    return page


def main() -> None:
    if len(sys.argv) < 2:
        sys.exit("usage: generate_routes.py <dx-output-dir> [--site https://example.com]")
    out_dir = Path(sys.argv[1]).resolve()
    global SITE
    SITE = DEFAULT_SITE.rstrip("/")
    if "--site" in sys.argv:
        SITE = sys.argv[sys.argv.index("--site") + 1].rstrip("/")

    root_index = out_dir / "index.html"
    if not root_index.is_file():
        sys.exit(f"{root_index} not found — run `dx build --release --platform web` first")
    template = root_index.read_text(encoding="utf-8")

    def write(route_path: str, content: str) -> None:
        target = out_dir / route_path.lstrip("/") / "index.html"
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(content, encoding="utf-8")
        print(f"  wrote {target.relative_to(out_dir)}")

    # ── /experience ──────────────────────────────────────────────────────────
    experience_json_ld = {
        "@context": "https://schema.org",
        "@type": "ProfilePage",
        "name": f"Experience — {AUTHOR}",
        "url": f"{SITE}/experience",
        "mainEntity": {
            "@type": "Person",
            "name": AUTHOR,
            "url": f"{SITE}/",
            "jobTitle": "Senior Software Engineer",
            "worksFor": {"@type": "Organization", "name": "Guardsix (formerly Logpoint)"},
            "address": {"@type": "PostalAddress", "addressLocality": "Kathmandu", "addressCountry": "NP"},
        },
    }
    experience_page = build_page(
        template,
        title=f"Experience — {AUTHOR}",
        description=(
            "Career history of Dipak Niroula — software engineer and architect: teams, products, "
            "contributions, and tech stacks at Guardsix (formerly Logpoint), Sarobar Technology, "
            "Softwarica College, Cosmos College, Prixa Technology, and RAIT."
        ),
        canonical_path="/experience",
        json_ld=experience_json_ld,
    )
    write("/experience", experience_page)

    # ── /writings ────────────────────────────────────────────────────────────
    posts = load_posts()
    writings_json_ld = {
        "@context": "https://schema.org",
        "@type": "CollectionPage",
        "name": f"Writings — {AUTHOR}",
        "url": f"{SITE}/writings",
        "description": "Longer notes on Python, software design, backend systems, and engineering with AI.",
        "mainEntity": {
            "@type": "ItemList",
            "itemListElement": [
                {
                    "@type": "ListItem",
                    "position": index,
                    "url": f"{SITE}/writings/{post['slug']}",
                    "name": post["title"],
                }
                for index, post in enumerate(posts, start=1)
            ],
        },
    }
    writings_page = build_page(
        template,
        title=f"Writings — {AUTHOR}",
        description=(
            "Longer notes on Python, software design, backend systems, and engineering with AI "
            "by Dipak Niroula."
        ),
        canonical_path="/writings",
        json_ld=writings_json_ld,
    )
    write("/writings", writings_page)

    # ── /writings/<slug> ─────────────────────────────────────────────────────
    for post in posts:
        canonical = f"{SITE}/writings/{post['slug']}"
        image = SITE + post["image"]
        article_json_ld = {
            "@context": "https://schema.org",
            "@graph": [
                {
                    "@type": "BlogPosting",
                    "@id": canonical + "#article",
                    "headline": post["title"],
                    "description": post["summary"] or post["title"],
                    "datePublished": post["date"],
                    "dateModified": post["date"],
                    "url": canonical,
                    "mainEntityOfPage": {"@type": "WebPage", "@id": canonical},
                    "image": [image],
                    "author": {"@type": "Person", "name": AUTHOR, "url": f"{SITE}/"},
                    "publisher": {"@type": "Person", "name": AUTHOR, "url": f"{SITE}/"},
                },
                {
                    "@type": "BreadcrumbList",
                    "itemListElement": [
                        {"@type": "ListItem", "position": 1, "name": "Home", "item": f"{SITE}/"},
                        {"@type": "ListItem", "position": 2, "name": "Writings", "item": f"{SITE}/writings"},
                        {"@type": "ListItem", "position": 3, "name": post["title"], "item": canonical},
                    ],
                },
            ],
        }
        post_page = build_page(
            template,
            title=f"{post['title']} — {AUTHOR}",
            description=post["summary"] or post["title"],
            canonical_path=f"/writings/{post['slug']}",
            image_path=post["image"],
            image_alt=post["title"],
            og_type="article",
            published_time=post["date"],
            json_ld=article_json_ld,
        )
        write(f"/writings/{post['slug']}", post_page)

    # ── 404.html (served for unknown paths; keep it out of search indexes) ──
    not_found = remove_tag(template, r'<link rel="canonical" href="[^"]*"\s*/>')
    not_found = set_meta(not_found, "name", "robots", "noindex, follow", insert=True)
    (out_dir / "404.html").write_text(not_found, encoding="utf-8")
    print("  wrote 404.html")

    # ── sitemap.xml ──────────────────────────────────────────────────────────
    newest = posts[0]["date"] if posts else ""
    urls = [
        (f"{SITE}/", newest, "monthly", "1.0"),
        (f"{SITE}/experience", newest, "monthly", "0.9"),
        (f"{SITE}/writings", newest, "weekly", "0.8"),
    ]
    urls += [(f"{SITE}/writings/{post['slug']}", post["date"], "monthly", "0.7") for post in posts]
    lines = ['<?xml version="1.0" encoding="UTF-8"?>', '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">']
    for loc, lastmod, changefreq, priority in urls:
        lines.append("  <url>")
        lines.append(f"    <loc>{xml_escape.escape(loc)}</loc>")
        if lastmod:
            lines.append(f"    <lastmod>{xml_escape.escape(lastmod)}</lastmod>")
        lines.append(f"    <changefreq>{changefreq}</changefreq>")
        lines.append(f"    <priority>{priority}</priority>")
        lines.append("  </url>")
    lines.append("</urlset>")
    (out_dir / "sitemap.xml").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"  wrote sitemap.xml ({len(urls)} urls)")

    # ── robots.txt ───────────────────────────────────────────────────────────
    (out_dir / "robots.txt").write_text(
        f"User-agent: *\nAllow: /\n\nSitemap: {SITE}/sitemap.xml\n", encoding="utf-8"
    )
    print("  wrote robots.txt")


if __name__ == "__main__":
    main()
