"""Writes the ui_shot script that pictures the dialogs in Arabic and English, light and dark.

usage: dialog-shots.py OUT_DIR SCRIPT.jsonl
"""
import json
import pathlib
import sys

DIALOGS = [
    ("alert", {"title": "DesignWaraq", "message": "The file could not be opened."}),
    ("newDocument", {}),
    ("documentSetup", None),  # opened as the menu opens it, so it holds the document's own values
    ("marginsAndColumns", {}),
    ("insertPages", {}),
    ("goToPage", {}),
    ("textFrameOptions", {}),
    ("paragraphStyleOptions", {}),
    ("findChange", {}),
    ("colorPicker", {}),
    ("swatchOptions", {}),
    ("insertTable", {}),
    ("pdfExport", {}),
    ("print", {}),
    ("preferences", {}),
    ("closeDocument", {"title": "Untitled-1"}),
]

out = pathlib.Path(sys.argv[1]).resolve()
out.mkdir(parents=True, exist_ok=True)
lines = []


def call(method, **params):
    # Commands go through the engine entry point; only `ui.*` are control-channel methods.
    if not method.startswith("ui."):
        method, params = "engine.execute", {"command": method, "params": params}
    lines.append({"method": method, "params": params})


for lang, code in (("ar", "ar"), ("en", "")):
    for theme in ("light", "dark"):
        call("app.language", lang=code)
        call("window.brightness", brightness=theme)
        for dialog, fields in DIALOGS:
            if fields is None:
                call("ui.menu.invoke", command="layout.documentSetup")
            else:
                call("ui.dialog.open", id=dialog, fields=fields)
            lines.append({"steps": 8})
            lines.append({"shot": str(out / f"{dialog}-{lang}-{theme}.png")})
            call("ui.dialog.cancel")
            lines.append({"steps": 3})
        call("help.about")
        lines.append({"steps": 8})
        lines.append({"shot": str(out / f"about-{lang}-{theme}.png")})
        lines.append({"method": "ui.key", "params": {"key": "Escape"}})
        lines.append({"steps": 3})

# Popups (the family's rule): one open at a time, and a press outside only closes. Document Setup in Arabic, light;
# the points are its Page Size list, its Intent list, the Facing Pages check box and Cancel.
call("app.language", lang="ar")
call("window.brightness", brightness="light")
call("ui.menu.invoke", command="layout.documentSetup")
lines.append({"steps": 8})


def click(x, y, shot):
    call("ui.click", x=x, y=y)
    lines.append({"steps": 8})
    lines.append({"shot": str(out / f"{shot}.png")})


click(769, 378, "popup-1-page-size-open")
click(785, 202, "popup-2-one-press-only-intent-open")
click(875, 314, "popup-3-press-outside-closed-box-unchanged")
click(769, 378, "popup-4-page-size-open")
click(516, 738, "popup-5-press-on-cancel-only-closed-the-list")

# The same rule on the program's own panel, with no dialog: one press on a second list closes the first and opens the
# second. The points are the Properties panel's Page list, then its Page Size list above it.
call("ui.dialog.cancel")
lines.append({"steps": 5})
click(62, 452, "popup-6-panel-page-list-open")
click(62, 183, "popup-7-one-press-only-page-size-open")



def picture(name):
    lines.append({"steps": 8})
    lines.append({"shot": str(out / f"{name}.png")})


# The home screen, the update bar and the licence (account) screen.
call("ui.key", key="Escape")
call("file.close")
for lang, code in (("ar", "ar"), ("en", "")):
    for theme in ("light", "dark"):
        call("app.language", lang=code)
        call("window.brightness", brightness=theme)
        picture(f"home-{lang}-{theme}")
call("file.newSample")
for lang, code in (("ar", "ar"), ("en", "")):
    call("app.language", lang=code)
    call("window.brightness", brightness="light")
    lines.append({"updateBar": "0.22.1-waraq.4"})
    picture(f"update-bar-{lang}")

# 150% scale on a 1920 x 1080 screen: 1280 x 720 points.
lines.append({"screen": [1280, 720], "ppp": 1.5})
for lang, code in (("ar", "ar"), ("en", "")):
    call("app.language", lang=code)
    picture(f"scale150-window-{lang}")
    for dialog in ("newDocument", "preferences"):
        call("ui.dialog.open", id=dialog, fields={})
        picture(f"scale150-{dialog}-{lang}")
        call("ui.dialog.cancel")
    call("ui.menu.invoke", command="layout.documentSetup")
    picture(f"scale150-documentSetup-{lang}")
    call("ui.dialog.cancel")
    call("help.about")
    picture(f"scale150-about-{lang}")
    call("ui.key", key="Escape")
    lines.append({"steps": 3})
lines.append({"screen": [1440, 900], "ppp": 2})

for state in ("signin", "expired", "activated"):
    for lang, code in (("ar", "ar"), ("en", "")):
        for theme in ("light", "dark"):
            call("app.language", lang=code)
            call("window.brightness", brightness=theme)
            lines.append({"account": state})
            picture(f"licence-{state}-{lang}-{theme}")

pathlib.Path(sys.argv[2]).write_text("".join(json.dumps(line) + "\n" for line in lines), encoding="utf-8")
