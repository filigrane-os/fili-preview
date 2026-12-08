#!/usr/bin/env python3
"""Every `win.name(...)` call of the QML must name a function of the window.

A function declared in a child item (the frame, a dialog) is not a property of the window: the call only fails when
the user triggers it ("Property ... is not a function")."""
import re
import sys
from pathlib import Path

QML = Path(__file__).resolve().parent.parent / "qml"
# Methods the window inherits from Qt
BUILTIN = {"close", "show", "hide", "raise", "requestActivate", "showNormal", "showFullScreen", "showMaximized",
           "showMinimized", "startSystemMove", "startSystemResize", "alert"}

main = (QML / "Main.qml").read_text()
# Functions of the window itself are indented once
declared = set(re.findall(r"^    function (\w+)\s*\(", main, re.M))
declared |= set(re.findall(r"^    (?:signal) (\w+)", main, re.M))
# Properties holding a function
declared |= set(re.findall(r"^    (?:readonly )?property var (\w+)", main, re.M))

errors = []
for path in sorted(QML.glob("*.qml")):
    for number, line in enumerate(path.read_text().splitlines(), 1):
        for name in re.findall(r"\bwin\.(\w+)\(", line.split("//")[0]):
            if name not in declared | BUILTIN:
                errors.append(f"{path.name}:{number}: win.{name}() is not a function of the window")

if errors:
    print("\n".join(errors), file=sys.stderr)
    sys.exit(1)
print("window calls: OK")
