"""
extract_docs.py — Extrae el contenido de los ficheros .docx y .pptx de docs/
a Markdown legible en docs/extraido/, usando solo la librería estándar.

Uso:  python tools/extract_docs.py
"""
import re
import zipfile
from pathlib import Path
from xml.etree import ElementTree as ET

DOCS = Path(__file__).resolve().parent.parent / "docs"
OUT = DOCS / "extraido"

NS = {
    "w": "http://schemas.openxmlformats.org/wordprocessingml/2006/main",
    "a": "http://schemas.openxmlformats.org/drawingml/2006/main",
    "p": "http://schemas.openxmlformats.org/presentationml/2006/main",
}

# Niveles de título en Word -> nivel Markdown
HEADING_RE = re.compile(r"^Heading(\d+)$")


def w_tag(tag):
    return f"{{{NS['w']}}}{tag}"


def para_text(p_el):
    """Texto concatenado de una <w:p>, incluyendo tabs y saltos."""
    parts = []
    for node in p_el.iter():
        if node.tag == w_tag("t"):
            parts.append(node.text or "")
        elif node.tag == w_tag("tab"):
            parts.append("\t")
        elif node.tag == w_tag("br"):
            parts.append("  \n")
    return "".join(parts).strip()


def para_style(p_el):
    pPr = p_el.find(w_tag("pPr"))
    if pPr is None:
        return None
    style = pPr.find(w_tag("pStyle"))
    return style.get(w_tag("val")) if style is not None else None


def extract_docx(path: Path):
    lines = [f"# {path.stem}", ""]
    with zipfile.ZipFile(path) as z:
        root = ET.fromstring(z.read("word/document.xml"))
    body = root.find(w_tag("body"))
    for p in body.iter(w_tag("p")):
        text = para_text(p)
        if not text:
            continue
        style = para_style(p) or ""
        m = HEADING_RE.match(style)
        if m:
            level = min(int(m.group(1)), 6)
            lines += ["", "#" * level + " " + text, ""]
        elif style.startswith("List"):
            lines.append("- " + text)
        else:
            lines += [text, ""]
    return "\n".join(lines) + "\n"


def a_tag(tag):
    return f"{{{NS['a']}}}{tag}"


def shape_texts(sp_el):
    """Textos de un <p:sp>, agrupados por párrafo (<a:p>)."""
    paras = []
    for ap in sp_el.iter(a_tag("p")):
        runs = [t.text or "" for t in ap.iter(a_tag("t"))]
        text = "".join(runs).strip()
        if text:
            paras.append(text)
    return paras


def slide_layout(z, rel_id):
    """Devuelve el nombre del layout de diapositiva si se puede resolver."""
    try:
        rels = ET.fromstring(z.read("ppt/slides/_rels/_rels.xml"))
    except KeyError:
        pass
    return None


def extract_pptx(path: Path):
    lines = [f"# {path.stem}", ""]
    with zipfile.ZipFile(path) as z:
        names = z.namelist()
        slide_files = sorted(
            (n for n in names if re.fullmatch(r"ppt/slides/slide\d+\.xml", n)),
            key=lambda n: int(re.search(r"(\d+)", n).group(1)),
        )
        for sf in slide_files:
            num = int(re.search(r"(\d+)", sf).group(1))
            root = ET.fromstring(z.read(sf))
            # --- notas del orador ---
            notes = ""
            try:
                rels = ET.fromstring(z.read(f"ppt/slides/_rels/slide{num}.xml.rels"))
                for rel in rels:
                    target = rel.get("Target", "")
                    if "notesSlide" in target:
                        npath = "ppt/notesSlides/" + target.split("/")[-1]
                        nroot = ET.fromstring(z.read(npath))
                        ntexts = [
                            t.text or ""
                            for t in nroot.iter(a_tag("t"))
                            if (t.text or "").strip()
                        ]
                        notes = " ".join(ntexts).strip()
                        break
            except KeyError:
                pass

            lines += [f"## Diapositiva {num}", ""]
            # Recorrer shapes en orden del árbol
            for sp in root.iter():
                if sp.tag in (
                    f"{{{NS['p']}}}sp",
                    f"{{{NS['p']}}}graphicFrame",
                    f"{{{NS['p']}}}grpSp",
                ):
                    texts = shape_texts(sp)
                    for t in texts:
                        if t == (texts[0] if texts else "") and len(t) < 80:
                            lines.append(f"**{t}**")
                        else:
                            lines.append("- " + t)
            if lines[-1] == f"## Diapositiva {num}":
                lines.append("*(sin texto)*")
            if notes:
                lines += ["", f"> 🗒️ **Notas:** {notes}"]
            lines.append("")
    return "\n".join(lines) + "\n"


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for f in sorted(DOCS.glob("*.docx")):
        md = extract_docx(f)
        dest = OUT / (f.stem + ".md")
        dest.write_text(md, encoding="utf-8")
        print(f"{dest.name}: {len(md)} caracteres")
    for f in sorted(DOCS.glob("*.pptx")):
        md = extract_pptx(f)
        dest = OUT / (f.stem + ".md")
        dest.write_text(md, encoding="utf-8")
        print(f"{dest.name}: {len(md)} caracteres")


if __name__ == "__main__":
    main()
