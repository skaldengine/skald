// Der Shader eines Spiels an Treffern von Strahlen: in Spiegelungen, im Licht der Umgebung und in Schatten durch
// Löcher. Dieselbe Funktion wie im Bild, nur mit gröberen Bildern, weil ein Strahl breiter ist. Nur in den Fassungen
// mit OWN.
#pragma once
#include "cluster.slang"
#include "own_api.slang"

/// Trifft der Strahl Boden? slot: Nummer des Materials im Netz
bool own_is_soil(Frame* f, Instance* i, uint slot) {
    return (i->flags & I_LAND) != 0 || (f->materials[i->materials[slot]].flags & M_TERRAIN) != 0;
}
/// Die getroffene Stelle. width: so breit ist der Strahl dort, in Metern
own::Point own_hit(Frame* f, Instance* i, Mesh* m, uint3 ix, float2 bc, float width) {
    Point a = ray_point(i, m, ix.x), b = ray_point(i, m, ix.y), c = ray_point(i, m, ix.z);
    float3 w = float3(1 - bc.x - bc.y, bc);
    float3 pa = a.pos, pb = b.pos, pc_ = c.pos, na = a.normal, nb = b.normal, nc = c.normal;
    if (i->skinned != nullptr) {
        SkinnedVertex* s = i->skinned;
        pa = s[ix.x].pos;
        pb = s[ix.y].pos;
        pc_ = s[ix.z].pos;
        na = unpack_n(s[ix.x].normal);
        nb = unpack_n(s[ix.y].normal);
        nc = unpack_n(s[ix.z].normal);
    }
    own::Point p = own_begin(f, i, xform(i->m0, i->m1, i->m2, pa * w.x + pb * w.y + pc_ * w.z));
    p.ray = true;
    p.local = a.pos * w.x + b.pos * w.y + c.pos * w.z;
    p.rest = normalize(a.normal * w.x + b.normal * w.y + c.normal * w.z);
    p.normal = xform_n(i->m0, i->m1, i->m2, na * w.x + nb * w.y + nc * w.z);
    p.uv = a.uv * w.x + b.uv * w.y + c.uv * w.z;
    p.color = unpack_u8(a.color) * w.x + unpack_u8(b.color) * w.y + unpack_u8(c.color) * w.z;
    // Richtungen und Zuwachs aus dem Dreieck selbst: So weit ändern sich Modell und uv auf der Breite des Strahls
    float3 rt = normalize(a.tangent - p.rest * dot(p.rest, a.tangent)), rb = cross(p.rest, rt);
    float hand = a.left != 0 ? -1 : 1;
    if (i->skinned != nullptr) {
        float3 t = unpack_n(i->skinned[ix.x].tangent & ~1u);
        p.tangent = float3(dot(i->m0.xyz, t), dot(i->m1.xyz, t), dot(i->m2.xyz, t));
        p.tangent = normalize(p.tangent - p.normal * dot(p.normal, p.tangent));
        p.across = cross(p.normal, p.tangent);
        p.turn = mul(transpose(float3x3(p.tangent, p.across, p.normal)), float3x3(rt, rb, p.rest));
    } else {
        p.tangent = normalize(mul(p.turn, rt));
        p.across = cross(p.normal, p.tangent);
    }
    p.across *= hand;
    p.dwx = p.tangent * width;
    p.dwy = p.across * width;
    float k = width / max(p.size, 1e-6);
    p.dlx = rt * k;
    p.dly = rb * k * hand;
    // Kachelung von uv über die Kanten: Wurzel aus dem Verhältnis der Flächen
    float2 u = b.uv - a.uv, v = c.uv - a.uv;
    float size = length(cross(b.pos - a.pos, c.pos - a.pos));
    float dense = sqrt(abs(u.x * v.y - u.y * v.x) / max(size, 1e-12)) * k;
    p.dux = float2(dense, 0);
    p.duy = float2(0, dense);
    return p;
}
/// Trifft der Strahl hier ein Loch?
bool own_open(Frame* f, Instance* i, Mesh* m, uint4 t, float2 bc) {
    Mine o = own_of(f, i, t.w);
    if (o.nr == 0 || own_plain(o.nr)) return false;
    own::Point p = own_hit(f, i, m, t.xyz, bc, .01);
#ifdef OWN_MOVES
    if ((i->flags & I_MOVED) != 0 && o.reach > 0) p.world += own_push(f, o.nr, o.now, o.reach, p);
#endif
    return own_hole_of(f, o.nr, o.now, p);
}
/// Ändert, was ein Treffer von den Lagen des Materials hat. at: der getroffene Ort, n zeigt gegen den Strahl d
void own_trace(Frame* f, Instance* i, Mesh* m, uint4 t, float2 bc, float3 at, float3 d, float width, inout float3 n,
    inout float3 color, inout float rough, inout float metal, out float3 glow) {
    glow = 0;
    Mine o = own_of(f, i, t.w);
    if (o.nr == 0 || own_plain(o.nr)) return;
    own::Point p = own_hit(f, i, m, t.xyz, bc, max(width, .001));
    p.view = -d;
    // Schon dass er dasteht, bremst jeden Strahl: Das Licht in einer Szene mit viel Wald brauchte 5,6 statt 3,5 ms
#ifdef OWN_MOVES
    if ((i->flags & I_MOVED) != 0 && o.reach > 0) {
        float3 bent = own_bent(f, o, p, p.normal);
        p.normal = dot(bent, p.normal) < 0 ? -bent : bent;
    }
#endif
    p.world = at;
    if (dot(p.normal, d) > 0) p.normal = -p.normal;
    if (own_is_soil(f, i, t.w)) {
        // Wie im Bild: Die Ecken einer Landschaft tragen dort, wo andere Netze Farbe und uv haben, etwas anderes
        if ((i->flags & I_LAND) != 0) p.color = 1;
        own_soil(p, f, float3(width, 0, 0), float3(0, 0, width));
    }
    own::Surface s;
    s.color = color;
    s.normal = p.normal;
    s.rough = rough;
    s.metal = metal;
    s.glow = 0;
    s.ao = 1;
    s.opacity = 1;
    own_surface_of(f, o.nr, o.now, s, p);
    color = clamp(s.color, 0, 1);
    rough = clamp(s.rough, .035, 1);
    metal = saturate(s.metal);
    glow = max(s.glow, 0) * i->glow;
    float l = length(s.normal);
    n = l > 1e-4 && l < 1e6 ? s.normal / l : p.normal;
    // Ein Strahl darf nicht von hinten auf seine Fläche sehen
    float nv = dot(n, d);
    if (nv > -.02) n = normalize(n - d * (nv + .02));
}
