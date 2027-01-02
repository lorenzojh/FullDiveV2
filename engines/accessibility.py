import ApplicationServices as AX
from AppKit import NSWorkspace

def trusted():
    return AX.AXIsProcessTrusted()

def attribute(element, name):
    try:
        error, value = AX.AXUIElementCopyAttributeValue(
            element, name, None
        )
        return value if error == 0 else None
    except Exception:
        return None

def frontmost():
    app = NSWorkspace.sharedWorkspace().frontmostApplication()
    return {
        "name": app.localizedName(),
        "pid": app.processIdentifier(),
        "bundle": app.bundleIdentifier()
    }

def active_window():
    if not trusted():
        raise PermissionError("Accessibility permission required")
    app = frontmost()
    root = AX.AXUIElementCreateApplication(app["pid"])
    window = attribute(root, "AXFocusedWindow")
    return {"app": app, "window": attribute(window, "AXTitle") if window is not None else None}


def inspect():
    if not trusted():
        raise PermissionError(
            "Enable macOS Accessibility permission first."
        )

    app = frontmost()
    root = AX.AXUIElementCreateApplication(app["pid"])
    window = attribute(root, "AXFocusedWindow")

    if window is None:
        return {"app": app, "elements": []}

    elements = []

    def walk(node, depth=0):
        if depth > 8 or len(elements) >= 100:
            return

        role = attribute(node, "AXRole")
        title = attribute(node, "AXTitle")
        description = attribute(node, "AXDescription")

        if role:
            elements.append({
                "role": str(role),
                "title": str(title or description or "")
            })

        children = attribute(node, "AXChildren") or []

        for child in children:
            walk(child, depth+1)

    walk(window)

    return {
        "app": app,
        "window": attribute(window, "AXTitle"),
        "elements": elements
    }

def focused_element():
    if not trusted():
        raise PermissionError("Accessibility permission required")

    root = AX.AXUIElementCreateSystemWide()
    node = attribute(root, "AXFocusedUIElement")

    if node is None:
        return None

    return {
        "role": attribute(node, "AXRole"),
        "title": attribute(node, "AXTitle")
    }
