#pragma once
#include "cloud_shade.slang"
#include "effect_shade.slang"
#include "effect_types.slang"
#include "lamp_cell.slang"
#include "lamp_shadow.slang"
#include "lamp_shape.slang"
#include "math.slang"
#include "roof.slang"
#include "sun_shadow.slang"
#include "view.slang"

static const uint LOOKS = 4, LAMPS_ON_ONE = 8;
static const float THICKNESS = .35;

float shown_at(int2 px) { return T2[pc.depth].Load(int3(clamp(px, int2(0), int2(pc.f->res) - 1), 0)).x; }
float3 place_at(int2 px) { return world_of(pc.f, (float2(px) + .5) * pc.f->res_inv, shown_at(px)); }
float3 shorter(float3 a, float3 b) { return dot(a, a) < dot(b, b) ? a : b; }
float3 turned_at(int2 px, float3 p) {
    float3 x = shorter(place_at(px + int2(1, 0)) - p, p - place_at(px - int2(1, 0)));
    float3 y = shorter(place_at(px + int2(0, 1)) - p, p - place_at(px - int2(0, 1)));
    float3 n = cross(x, y);
    n = dot(n, n) > 1e-20 ? normalize(n) : float3(0, 1, 0);
    return dot(n, pc.f->cam - p) < 0 ? -n : n;
}
bool on_picture(Frame* f, float3 p, out int2 px, out float w) {
    float4 q = mul(f->vp, float4(p, 1));
    w = q.w;
    px = 0;
    if (q.w <= f->near || any(abs(q.xy) >= q.w)) return false;
    px = int2((q.xy / q.w * .5 + .5) * f->res);
    return true;
}
void look_ahead(inout Part p, float3 dir, float reach) {
    Frame* f = pc.f;
    p.flags &= ~P_PLANE;
    for (uint k = 0; k <= LOOKS; k++) {
        int2 px;
        float w;
        if (!on_picture(f, p.pos + dir * (reach * float(k) / float(LOOKS)), px, w)) return;
        float z = shown_at(px);
        if (z <= 0) continue;
        float over = w - f->near / z;
        if (over < 0 || over > THICKNESS + reach / float(LOOKS)) continue;
        float3 s = place_at(px), n = turned_at(px, s);
        if (dot(n, dir) > 0) continue;
        p.flags |= P_PLANE;
        p.plane_n = pack_n(n);
        p.plane_d = dot(n, s);
        return;
    }
}

float3 ground_color(float3 p) {
    Frame* f = pc.f;
    float4 q = mul(f->vp_prev, float4(p, 1));
    if (pc.sheet_a == NONE || q.w <= f->near || any(abs(q.xy) >= q.w)) return .25;
    float3 c = T2[pc.sheet_a].SampleLevel(S_LINEAR, q.xy / q.w * .5 + .5, 0).rgb;
    c /= max(f->sun_color * (max(f->sun_dir.y, 0) / PI) + f->ambient, 1e-3);
    return c * (clamp(lum(c), .1, .5) / max(lum(c), 1e-4));
}

bool on_surface(FxBatch* b, inout uint s, out float3 p, out float3 n) {
    Frame* f = pc.f;
    Instance* i = f->instances + (b->thing - 1);
    p = n = 0;
    if (i->skinned != nullptr && b->tris > 0) {
        SkinnedVertex v = i->skinned[min(uint(rnd(s) * b->tris), b->tris - 1)];
        p = xform(i->m0, i->m1, i->m2, v.pos);
        n = xform_n(i->m0, i->m1, i->m2, unpack_n(v.normal));
        return true;
    }
    float4 ball = f->meshes[i->mesh].sphere;
    float3 mid = xform(i->m0, i->m1, i->m2, ball.xyz);
    float r = ball.w * i->scale;
    for (uint k = 0; k < 8; k++) {
        int2 px;
        float w;
        float3 o = float3(rnd(s), rnd(s), rnd(s)) * 2 - 1;
        if (dot(o, o) > 1 || !on_picture(f, mid + o * r, px, w) || shown_at(px) <= 0) continue;
        p = place_at(px);
        if (distance(p, mid) > r * 1.02) continue;
        n = turned_at(px, p);
        return true;
    }
    return false;
}

void light_up(inout Part p, float r, bool first, inout uint s) {
    Frame* f = pc.f;
    bool puff = kind_of(p)->look == L_SMOKE;
    float sun = sun_in_air(f, p.pos, r) * cloud_shade(f, p.pos), sky = open_sky(f, p.pos);
    if (puff && sun > 0) sun *= through_smoke(p.pos, f->sun_dir, r, 24, 5, s);
    if (puff && sky > 0) sky *= through_smoke(p.pos, float3(0, 1, 0), r, 12, 3, s);
    float3 sum = 0, way = 0, top = 0, top_d = float3(0, 1, 0);
    float best = 0;
    uint strongest = 0;
    Cell near = cell_at(f, p.pos);
    for (uint k = 0; k < min(near.n, LAMPS_ON_ONE); k++) {
        uint id = f->lamps->entries[near.at + k].light & 0xffff;
        Light l = f->lights[id];
        if ((l.flags & LF_KEYED) != 0) continue;
        Ray2Lamp q = to_lamp(l, p.pos, any_centre(l));
        float d2 = sq(q.dist);
        float3 c = q.e * (d2 / (d2 + sq(r) * 1.5 + .02));
        float g = lum(c);
        sum += c;
        way += q.dir * g;
        if (g <= best) continue;
        best = g;
        top = c;
        top_d = q.dir;
        strongest = id;
    }
    if (best > lum(sum) * .25) {
        float hidden = (1 - lamp_open(f, strongest, p.pos, top_d)) * .92;
        sum -= top * hidden;
        way -= top_d * (best * hidden);
    }
    float3 old = half4_of(p.lamp).rgb;
    float2 seen = lerp(unpack_u8(p.seen).xy, float2(sun, sky), first ? 1 : .4);
    p.seen = uint(saturate(seen.x) * 255 + .5) | uint(saturate(seen.y) * 255 + .5) << 8;
    p.lamp = to_half4(float4(lerp(old, sum, first ? 1 : .5), 0));
    p.lamp_dir = pack_n(normalize(way + float3(0, 1e-5, 0)));
}
