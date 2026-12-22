"""Kopien verteilen und Sammlungen anlegen"""

import bpy
import numpy as np


def scatter(name, pos, rot, scale, coll_src, idx=None, coll=None):
    """instances children of coll_src (sorted by name) at points"""
    pos = np.asarray(pos, np.float32)
    n = len(pos)
    me = bpy.data.meshes.new(name)
    me.vertices.add(n)
    me.vertices.foreach_set("co", pos.ravel())
    sc = np.asarray(scale, np.float32)
    sc = np.repeat(sc[:, None], 3, 1) if sc.ndim == 1 else sc
    for k, v in (("rot", rot), ("scl", sc)):
        a = me.attributes.new(k, "FLOAT_VECTOR", "POINT")
        a.data.foreach_set("vector", np.asarray(v, np.float32).ravel())
    a = me.attributes.new("idx", "INT", "POINT")
    a.data.foreach_set("value", np.zeros(n, np.int32) if idx is None else np.asarray(idx, np.int32))
    ob = bpy.data.objects.new(name, me)
    (coll or bpy.context.scene.collection).objects.link(ob)
    g = bpy.data.node_groups.new(name + "_gn", "GeometryNodeTree")
    g.interface.new_socket("Geometry", in_out="INPUT", socket_type="NodeSocketGeometry")
    g.interface.new_socket("Geometry", in_out="OUTPUT", socket_type="NodeSocketGeometry")
    N = g.nodes
    L = g.links
    i = N.new("NodeGroupInput")
    o = N.new("NodeGroupOutput")
    iop = N.new("GeometryNodeInstanceOnPoints")
    ci = N.new("GeometryNodeCollectionInfo")
    ci.inputs["Collection"].default_value = coll_src
    ci.inputs["Separate Children"].default_value = True
    ci.inputs["Reset Children"].default_value = True

    def attr(nm, t):
        x = N.new("GeometryNodeInputNamedAttribute")
        x.data_type = t
        x.inputs["Name"].default_value = nm
        return x.outputs["Attribute"]

    L.new(i.outputs[0], iop.inputs["Points"])
    L.new(ci.outputs[0], iop.inputs["Instance"])
    iop.inputs["Pick Instance"].default_value = True
    L.new(attr("idx", "INT"), iop.inputs["Instance Index"])
    e = N.new("FunctionNodeEulerToRotation")
    L.new(attr("rot", "FLOAT_VECTOR"), e.inputs[0])
    L.new(e.outputs[0], iop.inputs["Rotation"])
    L.new(attr("scl", "FLOAT_VECTOR"), iop.inputs["Scale"])
    L.new(iop.outputs[0], o.inputs[0])
    ob.modifiers.new("scatter", "NODES").node_group = g
    return ob


def new_coll(name, hidden=False):
    c = bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(c)
    if hidden:
        c.hide_render = True
        c.hide_viewport = True
    return c
