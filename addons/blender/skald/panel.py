"""The panel in the sidebar of the 3D view, and its buttons"""

import subprocess
import textwrap

import bpy

from . import send, settings, where


def game_of(context):
    s = context.scene.skald
    return where.game(bpy.path.abspath(s.game) if s.game else "", bpy.data.filepath)


class SKALD_OT_send(bpy.types.Operator):
    bl_idname = "skald.send"
    bl_label = "Bring into the game"
    bl_description = "Write the model into the game and import it. A running Skald shows it at once"

    def execute(self, context):
        if send.attempt(context):
            return {"FINISHED"}
        self.report({"ERROR"}, send.Status.text)
        return {"CANCELLED"}


class SKALD_OT_open(bpy.types.Operator):
    bl_idname = "skald.open"
    bl_label = "Open the game in Skald"
    bl_description = "Open the editor of Skald on this game. What you save here appears there"

    @classmethod
    def poll(cls, context):
        return game_of(context) is not None

    def execute(self, context):
        program = where.program(settings.chosen_program(context))
        if not program:
            self.report({"ERROR"}, "Skald was not found. Choose the program in the preferences of this add-on")
            return {"CANCELLED"}
        flags = getattr(subprocess, "CREATE_NO_WINDOW", 0)
        try:
            subprocess.Popen(
                [program, "--game", str(game_of(context)), "edit"],
                stdin=subprocess.DEVNULL,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
                creationflags=flags,
            )
        except OSError as e:
            self.report({"ERROR"}, f"Skald cannot be started: {e}")
            return {"CANCELLED"}
        return {"FINISHED"}


class SKALD_PT_panel(bpy.types.Panel):
    bl_label = "Skald"
    bl_space_type = "VIEW_3D"
    bl_region_type = "UI"
    bl_category = "Skald"

    def draw(self, context):
        s, box = context.scene.skald, self.layout.column()
        box.use_property_split = True
        box.use_property_decorate = False
        box.prop(s, "game")
        found = game_of(context)
        if found and not s.game:
            box.label(text=f"Found: {found.name}", icon="CHECKMARK")
        elif not found:
            box.label(text="No game.toml in it" if s.game else "Choose the folder of the game", icon="ERROR")
        box.prop(s, "kind")
        box.prop(s, "name")
        if s.kind == "SCENE":
            box.prop(s, "place")
        box.prop(s, "options")
        box.prop(s, "live")
        box.separator()
        box.operator("skald.send", icon="EXPORT")
        box.operator("skald.open", icon="PLAY")
        self.status(context, box)

    def status(self, context, box):
        now = send.Status
        if not now.text:
            return
        box = box.box().column(align=True)
        wide = max(24, int(context.region.width / (7.5 * context.preferences.system.ui_scale)))
        icon = "INFO" if now.good else "ERROR"
        for text in [now.text, *now.lines[:8]]:
            for line in textwrap.wrap(text, wide) or [""]:
                box.label(text=line, icon=icon)
                icon = "BLANK1"
        if len(now.lines) > 8:
            box.label(text=f"and {len(now.lines) - 8} more in the console", icon="BLANK1")


CLASSES = (SKALD_OT_send, SKALD_OT_open, SKALD_PT_panel)
