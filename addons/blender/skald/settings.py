"""What can be set: per scene, saved in the .blend file, and once for this computer in the preferences"""

import bpy
from bpy.props import BoolProperty, EnumProperty, StringProperty

KINDS = [
    ("FILE", "One model", "Everything that is visible becomes one model. The world origin is its origin"),
    ("COLLECTIONS", "Each collection", "Every collection of the scene becomes a model with its name"),
    ("OBJECTS", "Each object", "Every object becomes a model that stands on its own origin"),
    ("SCENE", "A scene", "Everything at its place, with lamps, sun, cameras and what moves"),
]


class SkaldSettings(bpy.types.PropertyGroup):
    live: BoolProperty(
        name="On every save",
        description="Bring it into the game whenever this file is saved",
        default=False,
    )
    game: StringProperty(
        name="Game",
        description="Folder with game.toml. Empty: the game this file lies in",
        subtype="DIR_PATH",
    )
    kind: EnumProperty(name="Bring", description="What becomes of this file", items=KINDS, default="FILE")
    name: StringProperty(
        name="Name",
        description="Name of the model in the game. Empty: the name of this file. For collections it goes in front",
    )
    place: StringProperty(name="Scene", description="Scene in the game. Empty: the name of the model")
    options: StringProperty(
        name="Options",
        description="More options of skald import, for example --calm --masks. Put a path with spaces in quotes",
    )


class SkaldPreferences(bpy.types.AddonPreferences):
    bl_idname = __package__

    program: StringProperty(
        name="Program",
        description="The program skald. Empty: the one that wrote this add-on, or the one on the PATH",
        subtype="FILE_PATH",
    )

    def draw(self, _context):
        self.layout.prop(self, "program")


CLASSES = (SkaldSettings, SkaldPreferences)


def chosen_program(context):
    addon = context.preferences.addons.get(__package__)
    return bpy.path.abspath(addon.preferences.program) if addon and addon.preferences.program else ""
