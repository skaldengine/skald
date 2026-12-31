#define WITH_CLEAR
#define FAR_MIRROR
#include "mirror_way.slang"
#include "mirrored.slang"
#include "rt_parts.slang"

static const float SMOOTH = .15;

float reach_at(Frame* f, uint2 px) {
    uint n = TU[pc.vis].Load(int3(px, 0));
    uint at = (n - 1) >> 7;
    if (n == 0 || at >= pc.clusters) return 0;
    uint2 c = pc.visible[at];
    Instance* i = f->instances + thing_of(c);
    if ((i->flags & I_LAND) != 0) return 0;
    Material* m = f->materials + i->materials[slab(f, f->meshes + i->mesh, c.y).c.counts >> 16];
    return (m->flags & (M_GLASS | M_GROOM)) != 0 ? 0 : m->glass.thick;
}
float3 bulbs(Frame* f, Lit s, uint2 px, inout uint r) {
    LampSurf c = face_of(s.p, s.n, s.v, T2[pc.albedo].Load(int3(px, 0)).rgb, s.mt);
    c.mirrors = true;
    uint channels = channels_at(f, pc.vis, pc.visible, int2(px));
    Draw lots = Draw(cell_at(f, s.p), 12, rnd(r));
    float3 sum = 0;
    uint id;
    float w;
    while (lots.next(f->lamps, id, w)) {
        Light l = f->lights[id];
        if ((l.flags & channels & 255) == 0) continue;
        Ray2Lamp y = to_lamp(l, s.p, l.kind <= L_SPOT ? 0 : .5);
        float3 diff, spec;
        lamp_on(c, l, y, diff, spec);
        if (lum(spec) * f->exposure < 1e-3) continue;
        if ((l.flags & LF_BARE) == 0 && shadowed(f, s.o, y.dir, .0005, y.free, 1)) continue;
        sum += spec * w * through(f, s.o, y.dir, y.free);
    }
    return limit(sum, f, 60);
}
struct Panel : Shiny {
    Frame* f;
    float far;
    bool at(int2 px, bool before, out float3 p, out float3 n) {
        p = n = 0;
        if (any(px < 0) || any(float2(px) >= f->res)) return false;
        float z = T2[before ? pc.prev_depth : pc.depth].Load(int3(px, 0)).x;
        if (z <= 0) return false;
        float4 q = float4((float2(px) + .5) * f->res_inv * 2 - 1, z, 1);
        q = before ? mul(f->inv_vp_prev, q) : mul(f->inv_vp, q);
        p = q.xyz / q.w;
        n = oct_dec(T2[before ? pc.prev_normal : pc.normal].Load(int3(px, 0)).xy * 2 - 1);
        return abs(length(p - (before ? f->cam_prev : f->cam)) - far) < far * .1;
    }
};
float2 shift_before(Frame* f) {
    float4 q = mul(f->vp_prev, mul(f->inv_vp_prev, float4(0, 0, .01, 1)));
    return -.5 * q.xy / q.w;
}
Trail way_of_image(Frame* f, Lit s, int2 px, out float2 way) {
    way = 0;
    if (f->reset != 0) return { float2(0), 1e3 };
    Met now = { MET.xyz, MET.w == 0 }, then = now;
    if (!now.sky) {
        Instance* i = f->instances + MET_BY;
        float4 m[3] = { i->m0, i->m1, i->m2 }, old[3] = { i->p0, i->p1, i->p2 };
        then.at = place_before(m, old, now.at);
    }
    Panel face = { f, s.dist };
    float2 uv = (float2(px) + .5) * f->res_inv, was = shift_before(f), here = uv - f->jitter * f->res_inv;
    float2 start = here + T2[pc.motion].Load(int3(px, 0)).xy + was;
    Trail t = image_before(face, px, start * f->res, f->cam, now, f->cam_prev, then);
    way = t.at * f->res_inv - was - here;
    return t;
}
float seen_before(Frame* f, int2 px) {
    float3 c = T2[pc.prev_hdr].Load(int3(clamp(px, int2(0), int2(f->res) - 1), 0)).rgb * f->exposure;
    return dot(c, float3(1)) / (1 + max(c.r, max(c.g, c.b)));
}
bool at_edge(Frame* f, Lit s, int2 px, int2 old, out float3 by_p, out float3 by_n) {
    by_p = by_n = 0;
    float2 k = across(seen_before(f, old), seen_before(f, old + int2(1, 0)), seen_before(f, old - int2(1, 0)),
        seen_before(f, old + int2(0, 1)), seen_before(f, old - int2(0, 1)));
    if (all(k == 0)) return false;
    Panel face = { f, s.dist };
    for (int i = 0; i < 4; i++) {
        float3 p, n;
        int2 to = i < 2 ? int2(1 - 2 * i, 0) : int2(0, 5 - 2 * i);
        if (!face.at(px + to, false, p, n)) return false;
        float much = dot(float2(to), k) * .5 * BESIDE;
        by_p += (p - s.p) * much;
        by_n += (n - s.n) * much;
    }
    return true;
}
float3 image_in(Frame* f, Lit s, uint2 px, float reach, out float4 way, inout uint r) {
    way = 0;
    float3 sum = 0, by_p = 0, by_n = 0;
    float dim = f->exposure * .3;
    uint rays = 1;
    for (uint i = 0; i < rays; i++) {
        Lit q = s;
        if (i > 0) {
            float side = i == 1 ? 1 : -1;
            q.p += by_p * side;
            q.o += by_p * side;
            q.n = normalize(s.n + by_n * side);
            q.v = normalize(f->cam - q.p);
        }
        float3 c = mirror_ray(f, q, px, 0, reach, r);
        sum += c / (1 + max(c.r, max(c.g, c.b)) * dim);
        if (i > 0) continue;
        way = float4(0, 0, 1e3, 1e5);
        float2 by, uv = (float2(px) + .5) * f->res_inv, paint = T2[pc.motion].Load(int3(px, 0)).xy;
        if (frames_mirrored(f, s.p, uv, paint, s.mt.x) >= LONG) continue;
        float far = MET.w == 0 ? 5e4 : length(MET.xyz - s.p);
        Trail t = way_of_image(f, s, int2(px), by);
        way = float4(by, t.off, far);
        if (t.off < 1 && at_edge(f, s, int2(px), int2(floor(t.at)), by_p, by_n)) rays = 3;
    }
    sum /= rays;
    return sum / max(1 - max(sum.r, max(sum.g, sum.b)) * dim, 1e-3);
}

[shader("compute")] [numthreads(8, 8, 1)]
void lighting_mirror(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    if (any(float2(id.xy) >= f->res)) return;
    float4 mt = T2[pc.material].Load(int3(id.xy, 0));
    if (mt.x >= SMOOTH || is_kind(mt.w, K_HAIR)) return;
    float reach = reach_at(f, id.xy);
    Lit s;
    if (reach <= 0 || !lit_at(f, id.xy, s)) return;
    PREV_HDR = pc.prev_hdr;
    PREV_DEPTH = pc.prev_depth;
    BEFORE = s.dist;
    spare(view(f));
    uint r = seed_of(id.xy, f->number, 31);
    float4 way;
    float3 c = image_in(f, s, id.xy, reach, way, r);
    RW[pc.out_diff][id.xy] = way;
    if (f->lamps->count > 0) c += bulbs(f, s, id.xy, r);
    RW[pc.out_spec][id.xy] = float4(min(select(isfinite(c), c, float3(0)), F16_MOST), -1);
}
