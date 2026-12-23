// Erste Wahl der Lampen: Lose aus dem Lichtgitter, dazu die Wahl des letzten Bildes an derselben Stelle der Welt.
#include "common.slang"
#include "lamp_face.slang"
#include "restir.slang"
#include "view.slang"

struct Push {
    Frame* f;
    Reservoir* old;
    Reservoir* now;
    uint2* visible; // Liste der gezeichneten Cluster, für die Lichtkanäle
    uint depth, normal, material, albedo, motion, vis, prev_depth, prev_normal;
    uint plain; // 1 = ohne Wiederverwendung, für Vergleichsbilder
};
[[vk::push_constant]] Push pc;

/// Wahl des letzten Bildes. Leer, wenn dort etwas anderes zu sehen war
Reservoir before(Frame* f, int2 px, LampSurf s, float3 ng, inout uint seed) {
    Reservoir r = { NO_LAMP, 0, 0, 0xffffffff };
    if (f->reset != 0 || pc.plain != 0) return r;
    float2 mv = T2[pc.motion].Load(int3(px, 0)).xy;
    float2 pu = (float2(px) + .5) * f->res_inv + mv, q = pu * f->res + float2(rnd(seed), rnd(seed)) - .5;
    int2 o = int2(floor(q));
    if (any(o < 0) || any(float2(o) >= f->res)) return r;
    float z = T2[pc.prev_depth].Load(int3(o, 0)).x;
    if (z <= 0) return r;
    float4 w = mul(f->inv_vp_prev, float4((float2(o) + .5) * f->res_inv * 2 - 1, z, 1));
    float3 n = oct_dec(T2[pc.prev_normal].Load(int3(o, 0)).zw * 2 - 1);
    float most = length(s.p - f->cam) * .012 + length(mv * f->res) * .004 + .01;
    if (abs(dot(ng, w.xyz / w.w - was_at(f, s.p, pu))) > most || dot(n, ng) < .6) return r;
    return pc.old[o.y * uint(f->res.x) + o.x];
}

[shader("compute")] [numthreads(8, 8, 1)]
void lamp_first(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    if (any(float2(id.xy) >= f->res)) return;
    int2 px = int2(id.xy);
    uint at = id.y * uint(f->res.x) + id.x;
    Reservoir r = { NO_LAMP, 0, 0, 0xffffffff };
    float z = T2[pc.depth].Load(int3(px, 0)).x;
    if (z <= 0) {
        pc.now[at] = r;
        return;
    }
    float3 p = world_of(f, (float2(px) + .5) * f->res_inv, z), ng;
    LampSurf s = read_face(f, px, p, pc.normal, pc.material, pc.albedo, ng);
    s.channels = channels_at(f, pc.vis, pc.visible, px);
    uint seed = seed_of(id.xy, f->number, 1);
    Cell c = cell_at(f, p);
    Draw d = Draw(c, c.n <= LAMPS_ALL ? LAMPS_ALL : LAMPS_DRAWN, rnd(seed));
    Reservoir old = before(f, px, s, ng, seed);
    r.dark = old.dark;
    float sum = 0, best = 0, w;
    uint k;
    while (d.next(f->lamps, k, w)) {
        Light l = f->lights[k];
        float2 u = any_spot(l) ? .5 : float2(rnd(seed), rnd(seed));
        uint m = pack_spot(u);
        float g = worth(s, l, to_lamp(l, p, spot_of(m))) * dim(r.dark, k);
        if (g <= 0) continue;
        sum += g * w;
        if (rnd(seed) * sum < g * w) {
            r.light = k;
            r.u = m;
            best = g;
        }
    }
    r.w = best > 0 ? sum / best : 0;
    uint m = 1;
    // Wer alle Lampen geprüft hat, lernt von früher nur noch, welche verdeckt sind
    if (!d.all) {
        uint lamp = old.light & 0xffff, mo = min(old.light >> 16, LAMPS_MEMORY);
        float g = old.w > 0 ? worth(f, s, lamp, old.u) * dim(r.dark, lamp) : 0;
        float a = sum, b = g * old.w * mo;
        if (rnd(seed) * (a + b) < b) {
            r.light = lamp;
            r.u = old.u;
            best = g;
        }
        m += mo;
        r.w = best > 0 ? (a + b) / (best * m) : 0;
    }
    r.light = (r.light & 0xffff) | m << 16;
    pc.now[at] = r;
}
