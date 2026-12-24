"""Skald: every save in Blender brings the model into the game. The panel is in the sidebar of the 3D view (N)."""

import bpy

from . import panel, send, settings

CLASSES = (*settings.CLASSES, *panel.CLASSES)


def register():
    for c in CLASSES:
        bpy.utils.register_class(c)
    bpy.types.Scene.skald = bpy.props.PointerProperty(type=settings.SkaldSettings)
    bpy.app.handlers.save_post.append(send.saved)


def unregister():
    if send.saved in bpy.app.handlers.save_post:
        bpy.app.handlers.save_post.remove(send.saved)
    send.stop()
    del bpy.types.Scene.skald
    for c in reversed(CLASSES):
        bpy.utils.unregister_class(c)
