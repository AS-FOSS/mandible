"""Copy docs/guide/ into a wiki checkout: pages named after their titles, README.md as Home.md, links adjusted, and
_Sidebar.md in the index's order.

Usage: python3 scripts/guide_to_wiki.py <wiki checkout> <git ref the links point at>"""
import os
import re
import sys

GUIDE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "docs", "guide")
REPO = "https://github.com/AS-FOSS/mandible"


def main() -> None:
    wiki, ref = sys.argv[1], sys.argv[2]
    pages = sorted(f for f in os.listdir(GUIDE) if f.endswith(".md"))
    titles, names = {}, {}
    for f in pages:
        text = open(os.path.join(GUIDE, f), encoding="utf-8").read()
        title = re.search(r"^# (.+)$", text, re.M).group(1).strip()
        titles[f] = title
        names[f] = "Home" if f == "README.md" else re.sub(r"[^A-Za-z0-9]+", "-", title).strip("-")
    for f in os.listdir(wiki):  # pages from an earlier copy go (a renamed page leaves no stale twin)
        if f.endswith(".md"):
            os.remove(os.path.join(wiki, f))

    def link(m):
        target = m.group(2)
        page, _, anchor = target.partition("#")
        if page in names:
            return f"]({names[page]}{'#' + anchor if anchor else ''})"
        if not re.match(r"^[a-z]+:", target) and not target.startswith("#"):
            path = os.path.normpath(os.path.join("docs/guide", page))
            return f"]({REPO}/blob/{ref}/{path}{'#' + anchor if anchor else ''})"
        return m.group(0)

    for f in pages:
        text = open(os.path.join(GUIDE, f), encoding="utf-8").read()
        text = re.sub(r"\A# .+\n+", "", text)  # GitHub prints the page name as the title
        text = re.sub(r"\]\(()([^)\s]+)\)", link, text)
        text += f"\n---\n_This page is copied from [docs/guide/{f}]({REPO}/blob/{ref}/docs/guide/{f}) at each release._\n"
        with open(os.path.join(wiki, names[f] + ".md"), "w", encoding="utf-8") as fh:
            fh.write(text)
    index = open(os.path.join(GUIDE, "README.md"), encoding="utf-8").read()
    order = [p for p in re.findall(r"\]\(([^)#]+\.md)\)", index) if p in names]
    seen, side = set(), ["**[Home](Home)**", ""]
    for p in order:
        if p not in seen:
            seen.add(p)
            side.append(f"- [{titles[p]}]({names[p]})")
    with open(os.path.join(wiki, "_Sidebar.md"), "w", encoding="utf-8") as fh:
        fh.write("\n".join(side) + "\n")


if __name__ == "__main__":
    main()
