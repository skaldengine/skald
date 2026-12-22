"""Kurzschrift für Shader-Knoten"""

import bpy


class Sh:
    """tiny DSL around shader nodes"""

    def __init__(s, name):
        s.mat = bpy.data.materials.new(name)
        s.mat.use_nodes = True
        s.t = s.mat.node_tree
        s.N = s.t.nodes
        s.L = s.t.links
        s.bsdf = s.N["Principled BSDF"]
        s.out = s.N["Material Output"]
        s._tc = None

    def set(s, inp, v):
        if hasattr(v, "links") or hasattr(v, "is_output"):
            s.L.new(v, inp)
        elif isinstance(v, (tuple, list)) and len(v) == 3 and inp.type == "RGBA":
            inp.default_value = (*v, 1)
        else:
            inp.default_value = v

    def n(s, typ, props=None, out=0, **inputs):
        x = s.N.new("ShaderNode" + typ)
        for k, v in (props or {}).items():
            setattr(x, k, v)
        for k, v in inputs.items():
            key = int(k[1:]) if k[0] == "_" and k[1:].isdigit() else k.replace("_", " ")
            s.set(x.inputs[key], v)
        return x.outputs[out]

    def obj(s):
        return s.n("TexCoord", out="Object")

    def pos(s):
        return s.n("NewGeometry", out="Position")

    def map(s, vec, scale=(1, 1, 1), loc=(0, 0, 0), rot=(0, 0, 0)):
        return s.n("Mapping", Vector=vec, Scale=scale, Location=loc, Rotation=rot)

    def noise(s, vec, scale, detail=4, rough=0.55, dist=0, out="Fac"):
        x = s.N.new("ShaderNodeTexNoise")
        s.L.new(vec, x.inputs["Vector"])
        for k, v in (("Scale", scale), ("Detail", detail), ("Roughness", rough), ("Distortion", dist)):
            s.set(x.inputs[k], v)
        return x.outputs[0 if out == "Fac" else 1]

    def voro(s, vec, scale, feature="F1", out="Distance", rand=1):
        x = s.N.new("ShaderNodeTexVoronoi")
        x.feature = feature
        s.L.new(vec, x.inputs["Vector"])
        x.inputs["Scale"].default_value = scale
        x.inputs["Randomness"].default_value = rand
        return x.outputs[out]

    def m(s, op, a, b=0.0, c=0.0, clamp=False):
        x = s.N.new("ShaderNodeMath")
        x.operation = op
        x.use_clamp = clamp
        for i, v in enumerate((a, b, c)):
            if i < len(x.inputs):
                s.set(x.inputs[i], v)
        return x.outputs[0]

    def ramp(s, f, a, b, c=0.0, d=1.0, smooth=True):
        x = s.N.new("ShaderNodeMapRange")
        x.interpolation_type = "SMOOTHSTEP" if smooth else "LINEAR"
        x.clamp = True
        for i, v in enumerate((f, a, b, c, d)):
            s.set(x.inputs[i], v)
        return x.outputs[0]

    def cramp(s, f, stops, interp="LINEAR"):
        x = s.N.new("ShaderNodeValToRGB")
        s.L.new(f, x.inputs[0])
        e = x.color_ramp.elements
        x.color_ramp.interpolation = interp
        while len(e) < len(stops):
            e.new(0.5)
        for k, (p, c) in zip(e, stops):
            k.position = p
            k.color = (*c, 1) if len(c) == 3 else c
        return x.outputs[0]

    def mix(s, f, a, b, blend="MIX"):
        x = s.N.new("ShaderNodeMix")
        x.data_type = "RGBA"
        x.blend_type = blend
        s.set(x.inputs[0], f)
        s.set(x.inputs[6], a)
        s.set(x.inputs[7], b)
        return x.outputs[2]

    def attr(s, name):
        return s.n("Attribute", dict(attribute_name=name), out="Fac")

    def bump(s, h, dist, strength=1.0, normal=None):
        x = s.N.new("ShaderNodeBump")
        s.set(x.inputs["Height"], h)
        x.inputs["Distance"].default_value = dist
        s.set(x.inputs["Strength"], strength)
        if normal:
            s.L.new(normal, x.inputs["Normal"])
        return x.outputs[0]

    def point(s):
        return s.n("NewGeometry", out="Pointiness")

    def p(s, **kw):
        for k, v in kw.items():
            s.set(s.bsdf.inputs[k.replace("_", " ")], v)
        return s

    def mixf(s, f, a, b):
        x = s.N.new("ShaderNodeMix")
        x.data_type = "FLOAT"
        s.set(x.inputs[0], f)
        s.set(x.inputs[2], a)
        s.set(x.inputs[3], b)
        return x.outputs[0]
