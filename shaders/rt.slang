// Licht per Raytracing: Sonne, Lampen, indirektes Licht und Spiegelungen. Ein Strahl pro Pixel und Art,
// den Rest erledigt das Entrauschen.
#include "brdf.slang"
#include "common.slang"
#include "ground_maps.slang"
#include "lamp_light.slang"
#include "math.slang"
#include "noise.slang"
#include "rays.slang"
#include "sky.slang"
#include "trace.slang"
#include "view.slang"

struct Push {
    Frame* f;
    Reservoir* now;
    Reservoir* last;
    uint2* visible;
    uint depth, normal, material, albedo, vis, prev_hdr, prev_depth, out_diff, out_spec, out_sun, quality;
    uint plain; // 1 = ohne Wiederverwendung, für Vergleichsbilder
};
[[vk::push_constant]] Push pc;

[shader("compute")] [numthreads(8, 8, 1)]
void lighting(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    if (any(float2(id.xy) >= f->res)) return;
    PREV_HDR = pc.prev_hdr;
    PREV_DEPTH = pc.prev_depth;
    float z = T2[pc.depth].Load(int3(id.xy, 0)).x;
    if (z <= 0) {
        RW[pc.out_diff][id.xy] = 0;
        RW[pc.out_spec][id.xy] = 0;
        RW[pc.out_sun][id.xy] = 1;
        return;
    }
    float2 uv = (float2(id.xy) + .5) * f->res_inv;
    float3 p = world_of(f, uv, z), v = normalize(f->cam - p);
    float dist = length(f->cam - p);
    float4 nn = T2[pc.normal].Load(int3(id.xy, 0));
    float3 n = oct_dec(nn.xy * 2 - 1), ng = oct_dec(nn.zw * 2 - 1);
    float4 mt = T2[pc.material].Load(int3(id.xy, 0));
    float a = max(mt.x * mt.x, .002);
    uint s = seed_of(id.xy, f->number, 0);
    // Startpunkt anheben: das Raytracing-Netz ist gröber als das gezeichnete, und Spuren im Schnee kennt es nicht
    float3 o = p + ng * (.0025 + dist * .0012);
    if (ng.y > .3) o.y += trail(f, p.xz).x * 1.05;

    // Sonne oder Mond
    float sun = 0;
    if (dot(n, f->sun_dir) > 0 || mt.z > 0) {
        float2 u = blue2(f, id.xy, 0);
        float3 t, b;
        basis(f->sun_dir, t, b);
        float r = sqrt(u.x) * f->sun_radius, k = 2 * PI * u.y;
        // Blätter sind von beiden Seiten beleuchtet: Der Strahl beginnt auf der Seite der Sonne
        float3 so = abs(mt.w - LEAF) < .02 && dot(ng, f->sun_dir) < 0 ? p - ng * (.004 + dist * .0012) : o;
        float3 sd = normalize(f->sun_dir + t * r * cos(k) + b * r * sin(k));
        sun = shadowed(f, so, sd, .0005, 300, 1) || touched(f, pc.depth, p, ng, sd, 300, u.x) ? 0 : 1;
    }

    float3 diff = 0, spec = 0;
    float hd = 0;
    // Lagerfeuer, Laternen, Fenster, Funkenschlag
    if (f->lamps->count > 0) {
        Sheets q = { pc.depth, pc.normal, pc.material, pc.albedo, pc.vis, pc.visible, pc.now, pc.last, pc.plain != 0 };
        Face c = face_of(p, n, v, T2[pc.albedo].Load(int3(id.xy, 0)).rgb, mt);
        c.channels = channels_at(f, pc.vis, pc.visible, int2(id.xy));
        lamp_light(f, q, int2(id.xy), c, ng, o, blue2(f, id.xy, 1), s, diff, spec);
        spec = limit(spec, f, 60);
    }
    // Indirektes Licht
    if (pc.quality > 0) {
        float3 d = cosine_dir(n, blue2(f, id.xy, 2));
        if (dot(d, ng) < 0) d = reflect(d, ng);
        Hit h = trace(f, o, d, 60, .08);
        diff += limit(shade(f, h, d, s, 0), f, 12);
        hd = h.t;
    } else
        diff += lerp(f->ambient * .30, f->ambient, n.y * .5 + .5);
    // Spiegelungen: nur wo man sie sieht
    if (pc.quality > 0 && mt.x < .62) {
        float3 t, b;
        basis(n, t, b);
        float3 vt = float3(dot(v, t), dot(v, b), max(dot(v, n), .02));
        float3 m = sample_vndf(vt, a, blue2(f, id.xy, 3));
        float3 dt = reflect(-vt, m);
        float3 d = normalize(t * dt.x + b * dt.y + n * dt.z);
        if (dot(d, ng) < 0) d = reflect(d, ng);
        Hit h = trace(f, o, d, 80, .003 + mt.x * .15);
        float3 c, front = shade(f, h, d, s, 1 - smoothstep(.015, .10, a));
        Light l;
        if (f->lamps->shown_n > 0 && lamp_seen(f, o, d, h.t, c, l)) front = c * (1 - gloss_share(l, a));
        spec += limit(front, f, 40);
    } else
        spec += lerp(sky_map(f, reflect(-v, n), 5) * smoothstep(-.4, .5, reflect(-v, n).y), diff, .55);
    RW[pc.out_diff][id.xy] = float4(select(isfinite(diff), diff, float3(0)), hd);
    RW[pc.out_spec][id.xy] = float4(select(isfinite(spec), spec, float3(0)), 0);
    RW[pc.out_sun][id.xy] = sun;
}
