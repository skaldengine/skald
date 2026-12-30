#pragma once
#include "glass_light.slang"
#include "view.slang"

static const float LEAST = 1.0 / 2048;

bool unseen(Frame* f, uint id, uint prim, float2 bc, float3 o, float3 d, float t, float tmax) {
    Instance* i = f->instances + id;
    uint4 ix = ray_tri(i, f->meshes + i->mesh, prim);
    Material* m = f->materials + i->materials[ix.w];
    Glass* g = &m->glass;
    if (g->kind != G_VEIL) return false;
    float keep = saturate(1 - abs(i->dissolve)), room = saturate((tmax - t) / g->soft);
    if (keep <= 0) return true;
    bool own = false;
#ifdef OWN
    own = (m->flags & M_OWN) != 0;
#endif
    if (!own && g->ragged <= 0 && g->thick <= 0 || g->edge > 0 && room < 1) return false;
    Pane a = pane_at(f, id, prim, bc);
    float3 side = cross(a.e1, a.e2), flat;
    if (i->skinned != nullptr) {
        SkinnedVertex* k = i->skinned;
        side = cross(k[ix.y].pos - k[ix.x].pos, k[ix.z].pos - k[ix.x].pos);
        flat = normalize(side);
    } else
        flat = xform_n(i->m0, i->m1, i->m2, side);
    if (dot(flat, a.n) < 0) flat = -flat;
    Veil v = veil(f, *g, a.lp, a.uv, flat, abs(dot(flat, d)), i->variation);
    float width = t * 2 * pixel_size(f);
    float3 col = stain(a, texels(a, length(side) * sq(i->scale), width)).rgb, glow = m->emissive * i->glow * col * v.y;
#ifdef OWN
    if (own) own_veil(f, i, ix, bc, o + d * t, d, width, false, col, glow, v.a);
#endif
    float w = v.a * smoothstep(0, 1, room) * keep;
    return w * max(1, max(glow.r, max(glow.g, glow.b)) * f->exposure) <= LEAST;
}
