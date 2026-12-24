"""Writes the model as .glb into art/blender/ of the game and lets skald import it beside Blender's own work.

A running `skald dev` or `skald edit` watches the folder of the game and shows the new model by itself."""

import os
import subprocess
import tempfile
import time
from contextlib import nullcontext

import bpy
from bpy.app.handlers import persistent

from . import settings, where

# Where the .glb files go. Skald neither watches nor ships the folder art of a game
FOLDER = ("art", "blender")


class Status:
    """What the panel shows"""

    text, lines, good = "", [], True


class Order:
    def __init__(self, name, call, notes):
        self.name, self.call, self.notes = name, call, notes
        self.process = self.output = None

    def start(self):
        self.output = tempfile.TemporaryFile()
        # On Windows a console window would open for every import
        flags = getattr(subprocess, "CREATE_NO_WINDOW", 0)
        self.process = subprocess.Popen(
            self.call, stdin=subprocess.DEVNULL, stdout=self.output, stderr=subprocess.STDOUT, creationflags=flags
        )

    def end(self):
        good = self.process.wait() == 0
        self.output.seek(0)
        text = self.output.read().decode("utf8", "replace")
        self.output.close()
        print(text)
        done.append((self.name, good, where.result(good, text) + self.notes))
        tell()


# Orders, and what became of them since the last save
waiting, running, done = [], [], []


def tell():
    """A failure among many models must not be hidden by the one that came after it"""
    bad = [d for d in done if not d[1]]
    names = ", ".join(d[0] for d in bad or done)
    front = (lambda n: f"{n}: ") if len(done) > 1 else (lambda _: "")
    lines = [front(name) + line for name, _, all_ in bad or done for line in all_]
    say(f"{names} {'failed' if bad else 'in the game'}, {time.strftime('%H:%M:%S')}", not bad, lines)


def say(text, good=True, lines=()):
    Status.text, Status.good, Status.lines = text, good, list(lines)
    for w in bpy.context.window_manager.windows:
        for a in w.screen.areas:
            if a.type == "VIEW_3D":
                a.tag_redraw()


# ---- What becomes of the file
def meshes(objects):
    return [o for o in objects if o.type == "MESH" and o.visible_get()]


def plan(scene):
    """Name of the file, objects in it, options for the exporter and for skald"""
    s = scene.skald
    blend = os.path.splitext(os.path.basename(bpy.data.filepath))[0]
    name = where.file_name(s.name or blend)
    if s.kind == "COLLECTIONS":
        front = f"{s.name}_" if s.name else ""
        all_ = [(c, meshes(c.all_objects)) for c in scene.collection.children]
        return [(where.file_name(front + c.name), o, {"collection": c.name}, []) for c, o in all_ if o]
    more, call = {}, []
    if s.kind == "OBJECTS":
        call = ["--split"]
    elif s.kind == "SCENE":
        more, call = {"export_cameras": True}, ["--scene", where.scene_name(s.place or name)]
    return [(name, meshes(scene.objects), more, call)]


def export(context, path, objects, more):
    """Returns what has to be said about it"""
    # With shape keys the exporter cannot apply modifiers: it would lose the shapes
    shaped = next((o.name for o in objects if o.data.shape_keys), None)
    kept = shaped and any(m.type != "ARMATURE" and m.show_viewport for o in objects for m in o.modifiers)
    want = {
        "export_format": "GLB",
        "export_apply": not shaped,
        "export_lights": True,
        "use_visible": True,
        "use_active_scene": True,
        "check_existing": False,
        **more,
    }
    try:
        known = bpy.ops.export_scene.gltf.get_rna_type().properties.keys()
    except (AttributeError, KeyError) as e:
        raise RuntimeError("Turn on the add-on 'glTF 2.0 format' in the preferences, Skald needs it") from e
    if lost := [k for k in more if k not in known]:
        raise RuntimeError(f"The glTF add-on of this Blender is too old, it does not know {', '.join(lost)}")
    # The exporter leaves edit mode. Who saves in the middle of their work wants to go on there
    active = context.view_layer.objects.active
    mode = active.mode if active else "OBJECT"
    # The old file stays until the new one is complete
    side = os.path.join(os.path.dirname(path), f".{os.path.basename(path)}")
    try:
        bpy.ops.export_scene.gltf(filepath=side, **{k: v for k, v in want.items() if k in known})
        os.replace(side, path)
    finally:
        if active and active.mode != mode:
            bpy.ops.object.mode_set(mode=mode)
        if os.path.exists(side):
            os.remove(side)
    return [f"Modifiers are not applied, because {shaped} has shape keys"] if kept else []


# ---- Into the game
def send(context):
    """Raises an error with a sentence that says what is missing"""
    s = context.scene.skald
    if not bpy.data.filepath:
        raise RuntimeError("Save this file first, the model gets its name from it")
    game = where.game(bpy.path.abspath(s.game) if s.game else "", bpy.data.filepath)
    if not game:
        raise RuntimeError("Choose the folder of the game, the one with game.toml in it")
    program = where.program(settings.chosen_program(context))
    if not program:
        raise RuntimeError("Skald was not found. Choose the program in the preferences of this add-on")
    todo = plan(context.scene)
    if not any(o for _, o, _, _ in todo):
        raise RuntimeError("Nothing to bring: no mesh is visible")
    folder = os.path.join(game, *FOLDER)
    os.makedirs(folder, exist_ok=True)
    done.clear()
    for name, objects, more, call in todo:
        path = os.path.join(folder, f"{name}.glb")
        notes = export(context, path, objects, more)
        call = [program, "--game", str(game), "import", path, *call, *where.words(s.options)]
        # Saved twice in a row: the older order has nothing to do any more
        waiting[:] = [w for w in waiting if w.name != name]
        waiting.append(Order(name, call, notes))
    say(f"Importing {todo[0][0] if len(todo) == 1 else f'{len(todo)} models'} …")
    if bpy.app.background:
        while tick() is not None:
            time.sleep(0.05)
    elif not bpy.app.timers.is_registered(tick):
        bpy.app.timers.register(tick, first_interval=0.1)


def tick():
    """One import after the other. Returns when to look again, None if everything is done"""
    if running:
        if running[0].process.poll() is None:
            return 0.2
        running.pop().end()
    while waiting:
        order = waiting.pop(0)
        try:
            order.start()
        except OSError as e:
            done.append((order.name, False, [f"Skald cannot be started: {e}"]))
            tell()
            continue
        running.append(order)
        return 0.2
    return None


def stop():
    waiting.clear()
    if bpy.app.timers.is_registered(tick):
        bpy.app.timers.unregister(tick)


def attempt(context):
    try:
        send(context)
        return True
    except (RuntimeError, OSError) as e:
        text = str(e).strip().splitlines()
        say(text[-1].removeprefix("Error: ") if text else type(e).__name__, False)
        return False


@persistent
def saved(*_):
    window = bpy.context.window or next(iter(bpy.context.window_manager.windows), None)
    with bpy.context.temp_override(window=window) if window else nullcontext():
        if bpy.context.scene.skald.live:
            attempt(bpy.context)
