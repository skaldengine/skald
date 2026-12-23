// Ein Schleier, dessen Aussehen ein Shader des Spiels ändert: Schild, Geist, Kette aus Licht. Dieselbe Funktion wie bei
// Festem, dazu die Deckkraft. Nur in den Fassungen mit OWN, siehe crates/skald-render/src/own.
#pragma once
#include "own_rays.slang"

/// t: Ecken und Material im Netz, at: der getroffene Ort, width: Breite des Blicks dort in Metern
/// ray: nicht die Kamera sieht hin, sondern ein Strahl
void own_veil(Frame* f, Instance* i, uint4 t, float2 bc, float3 at, float3 d, float width, bool ray,
    inout float3 color, inout float3 glow, inout float opacity) {
    Mine o = own_of(f, i, t.w);
    if (o.nr == 0) return;
    own::Point p = own_hit(f, i, f->meshes + i->mesh, t.xyz, bc, max(width, 1e-4));
    p.world = at;
    p.view = -d;
    p.ray = ray;
    if (dot(p.normal, d) > 0) p.normal = -p.normal;
    own::Surface s;
    s.color = color;
    s.normal = p.normal;
    s.rough = 1;
    s.metal = 0;
    s.glow = glow;
    s.ao = 1;
    s.opacity = opacity;
    own_surface_of(f, o.nr, o.now, s, p);
    float all = dot(s.color + s.glow, float3(1)) + s.opacity;
    if (!isfinite(all)) {
        opacity = 0;
        return;
    }
    color = clamp(s.color, 0, 1);
    glow = clamp(s.glow, 0, 6e4);
    opacity = saturate(s.opacity);
}
