"""Reads the tree of the spike the way a screen reader does, then presses the second row."""
import time

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi  # noqa: E402

Atspi.init()


def walk(node, depth=0):
    yield node, depth
    for at in range(node.get_child_count()):
        child = node.get_child_at_index(at)
        if child:
            yield from walk(child, depth + 1)


def show(app):
    for node, depth in walk(app):
        states = node.get_state_set()
        marks = [s for s in ("SELECTED", "FOCUSABLE") if states.contains(getattr(Atspi.StateType, s))]
        actions = node.get_n_actions() if node.get_action_iface() else 0
        print("  " * depth + f"{node.get_role_name()} {node.get_name()!r} {marks} actions={actions}")


for _ in range(40):
    desktop = Atspi.get_desktop(0)
    apps = [desktop.get_child_at_index(i) for i in range(desktop.get_child_count())]
    nodes = [n for app in apps if app for n, _ in walk(app)]
    row = [n for n in nodes if n.get_name() == "Ops" and n.get_action_iface()]
    if row:
        break
    time.sleep(0.25)
for app in apps:
    show(app)
if row:
    print("press 'Ops':", row[0].do_action(0))
    time.sleep(1)
    for app in apps:
        show(app)
