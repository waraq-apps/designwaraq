"""CI: rasterise the exported PDF with an independent engine (PDFium) and print its text."""
import sys
import unicodedata

import pypdfium2 as pdfium

sys.stdout.reconfigure(encoding="utf-8")
pdf = pdfium.PdfDocument(sys.argv[1])
page = pdf[0]
page.render(scale=2).to_pil().save(sys.argv[2])
text = page.get_textpage().get_text_range()
print(text)
folded = unicodedata.normalize("NFKC", text)
words = ["المشروع", "التنفيذ", "Revit", "19650", "السلام", "المرحلة"]
print("search in PDF text:", {w: ("logical" if w in folded else "reversed" if w[::-1] in folded else "no") for w in words})
if "�" in text or not text.strip():
    sys.exit("PDF has no usable text")
