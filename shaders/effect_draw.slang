// Teilchen zeichnen: ein Viereck je Teilchen, von fern nach nah. Was darauf zu sehen ist, steht in effect_look.slang.
#pragma once
#include "effect_look.slang"
#include "effect_look_more.slang"
#include "effect_types.slang"
#include "mask.slang"

static const float2 Q[6] = { float2(-1, -1), float2(1, -1), float2(1, 1), float2(-1, -1), float2(1, 1), float2(-1, 1) };

/// Nebel zwischen Kamera und p, aus dem Volumen
float4 air_at(Frame* f, float4 q) {
    float s = pow(saturate(q.w / f->fog_far), 1 / 2.2);
    return T3[f->fog_tex].SampleLevel(S_LINEAR, float3(q.xy / q.w * .5 + .5, s), 0);
}
/// Achsen eines Blattes, das sich im Fallen überschlägt oder am Boden liegt
void leaf_axes(Part p, FxKind* k, out float3 x, out float3 y) {
    if ((p.flags & P_REST) != 0) {
        basis(unpack_n(p.plane_n), x, y);
        float3 t = x * cos(p.turn) + y * sin(p.turn);
        y = y * cos(p.turn) - x * sin(p.turn);
        x = t;
        return;
    }
    float a = p.turn * 7 + p.age * k->spin * lerp(.6, 1.4, frac(p.turn * 3.7)), b = a * .37 + p.turn;
    float3 n = normalize(float3(sin(a) * .8, cos(b) * .9, cos(a) * .7) + 1e-3);
    basis(n, x, y);
    float3 t = x * cos(b) + y * sin(b);
    y = y * cos(b) - x * sin(b);
    x = t;
}
/// haze: nur das zeichnen, was das Bild verbiegt, sonst alles andere
Look put(uint vi, bool haze) {
    Frame* f = pc.f;
    Part p = pc.parts[pc.lists[pc.cap * 3 + vi / 6]];
    FxKind* k = pc.kinds + p.kind;
    float life = p.age / p.life;
    float2 e = Q[vi % 6];
    Look o = {};
    if ((k->look >= L_HAZE) != haze) return o;
    float3 v = f->cam - p.pos;
    float d = max(length(v), 1e-3);
    v /= d;
    float3 rt = float3(f->view[0].xyz), up = float3(f->view[1].xyz), to = float3(f->view[2].xyz);
    float size = p.size * size_over(k, life);
    float4 c = half4_of(p.tint) * color_over(k, life);
    // Kleiner als ein Bildpunkt: nicht kleiner zeichnen, sondern durchsichtiger
    float px = size * f->lod_px / d * 2;
    bool streak = k->stretch > 0;
    if (k->look != L_SMOKE && px < 1.15) {
        size *= 1.15 / max(px, .01);
        c.a *= streak ? px / 1.15 : sq(px / 1.15);
    }
    float angle = p.turn + (k->spin != 0 ? p.age * k->spin * (frac(p.turn * 5.3) - .5) * 2 : 0);
    float2 h = e;
    float speed = length(p.vel);
    // Was sich im Flug überschlägt, steht frei im Raum statt zur Kamera
    bool flat = k->look == L_LEAF || k->look == L_SHARD || k->look == L_PAPER;
    if (flat) {
        leaf_axes(p, k, rt, up);
        o.key_dir = cross(rt, up);
    } else if (streak && speed > .05) {
        float3 dir = p.vel / speed, side = cross(dir, v);
        if (dot(side, side) > 1e-5) {
            rt = normalize(side);
            up = dir * (1 + speed * k->stretch / size);
            h.y -= .35 * saturate(speed * k->stretch / size); // die Spitze liegt vorn
        }
        angle = 0;
    } else if (k->look == L_FLAME) {
        h = float2(e.x * .8, e.y * 1.5 + .8);
        angle = 0;
    } else {
        float2 r = float2(cos(angle), sin(angle));
        h = float2(e.x * r.x - e.y * r.y, e.x * r.y + e.y * r.x);
    }
    float3 at = p.pos + (rt * h.x + up * h.y) * size;
    o.pos = mul(f->vp, float4(at, 1));
    o.uv = e;
    o.w = o.pos.w;
    // Vor der Linse auflösen
    float close = k->look == L_SMOKE || k->look == L_FLAME ? smoothstep(.15, .9 + size, d) : smoothstep(.12, .5, d);
    c.a *= close;
    o.fog = air_at(f, mul(f->vp, float4(p.pos, 1)));
    // Drehung des Vierecks, damit das Licht auf dem gedrehten Ballen aus der richtigen Richtung kommt
    float2 r = float2(cos(angle), sin(angle));
    float3x3 view = float3x3(rt * r.x + up * r.y, up * r.x - rt * r.y, to);
    if (k->lit > 0) {
        float4 seen = unpack_u8(p.seen);
        float3 l = f->sun_dir, ld = unpack_n(p.lamp_dir), lamp = half4_of(p.lamp).rgb;
        o.sun = f->sun_color * seen.x * k->lit;
        o.lamp = lamp * k->lit;
        o.sky = f->ambient * lerp(.25, 1, seen.y) * k->lit;
        o.back = saturate(dot(-v, l));
        if (!flat) o.key_dir = mul(view, l);
        o.lamp_dir = flat ? ld : mul(view, ld);
    }
    o.color = c;
    o.k = float4(k->look, frac(p.turn * 1.273), life, k->soft);
    o.size = size;
    o.lit = k->lit;
    return o;
}
[shader("vertex")]
Look fx_vs(uint vi: SV_VertexID) { return put(vi, false); }
/// Auf der falschen Seite des Glases? w: Tiefe
bool other_side(float2 px, float w) {
    uint side = pc.pane & 3;
    if (side == 0) return false;
    float z = abs(T2[pc.pane >> 2].Load(int3(px, 0)).x);
    return side == 1 ? z == 0 || w <= z : z > 0 && w > z;
}
[shader("fragment")]
Over fx_fs(Look v) {
    if (other_side(v.pos.xy, v.w)) discard;
    float4 c = v.k.x > L_MOTE + .5 ? more_of(v) : seen_as(v);
    if (max(c.a, lum(c.rgb)) <= 0) discard;
    c.rgb = c.rgb * v.fog.a + v.fog.rgb * c.a;
    return over(pc.f, c);
}
