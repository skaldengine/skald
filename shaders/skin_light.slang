// Licht wandert ein Stück durch die Haut, bevor es wieder austritt: Rot weit, Blau kaum. `gather` rechnet das Licht auf
// der Haut aus, `spread` verteilt es nach dem Streuprofil von Burley (2015).
#include "face_light.slang"
#include "noise.slang"
#include "view.slang"

struct Push {
    Frame* f;
    uint depth, normal, material, albedo, diff, spec, sun, src, dst;
};
[[vk::push_constant]] Push pc;

[shader("compute")] [numthreads(8, 8, 1)]
void gather(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    int3 px = int3(id.xy, 0);
    if (any(float2(id.xy) >= f->res)) return;
    float4 m = T2[pc.material].Load(px);
    float z = T2[pc.depth].Load(px).x;
    if (z <= 0 || !is_kind(m.w, K_SKIN)) {
        RW[pc.dst][id.xy] = 0;
        return;
    }
    float3 p = world_of(f, (float2(id.xy) + .5) * f->res_inv, z);
    float4 nn = T2[pc.normal].Load(px) * 2 - 1;
    float3 c = on_skin(f, p, oct_dec(nn.xy), oct_dec(nn.zw), T2[pc.albedo].Load(px).a, T2[pc.diff].Load(px).rgb,
        T2[pc.spec].Load(px).rgb, T2[pc.sun].Load(px).x);
    RW[pc.dst][id.xy] = float4(select(isfinite(c), c, float3(0)), f->near / z);
}

/// Streuprofil: Anteil, der r Millimeter weiter austritt. d: Weite je Farbe
float3 profile(float r, float3 d) {
    r = max(r, .01);
    return (exp(-r / d) + exp(-r / (3 * d))) / (8 * PI * d * r);
}

static const uint TAPS = 20;
[shader("compute")] [numthreads(8, 8, 1)]
void spread(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    if (any(float2(id.xy) >= f->res)) return;
    float4 c = T2[pc.src].Load(int3(id.xy, 0));
    if (c.a <= 0) {
        RW[pc.dst][id.xy] = 0;
        return;
    }
    float2 uv = (float2(id.xy) + .5) * f->res_inv;
    float z = f->near / c.a;
    // Bildpunkte je Millimeter
    float px = .001 / max(length(world_of(f, uv + float2(f->res_inv.x, 0), z) - world_of(f, uv, z)), 1e-7);
    float3 d = float3(1.55, .52, .30) * T2[pc.material].Load(int3(id.xy, 0)).y * 2;
    float2 u = blue2(f, id.xy, 7);
    if (d.x * px < .12) {
        RW[pc.dst][id.xy] = c;
        return;
    }
    d = max(d, .02);
    float3 sum = 0, all = 0;
    for (uint k = 0; k < TAPS; k++) {
        // Abwechselnd nach dem roten und nach dem blauen Profil ziehen, jede vierte Probe aus dessen engem Teil
        float w = (k & 1) != 0 ? d.z : d.x, x = ((k >> 1) + u.x) / float(TAPS / 2);
        float r = -log(max(1 - x, .004)) * w * (((k >> 1) & 3) == 1 ? 1 : 3);
        float a = (k + u.y) * 2.399963;
        int2 q = int2(floor(float2(id.xy) + .5 + float2(cos(a), sin(a)) * r * px));
        if (any(q < 0) || any(float2(q) >= f->res)) continue;
        float4 s = T2[pc.src].Load(int3(q, 0));
        if (s.a <= 0) continue;
        // Über die Tiefe gemessen ist der Weg länger: Die Nase färbt nicht auf die Wange dahinter ab
        float far = sqrt(r * r + sq((s.a - c.a) * 1000));
        float3 g = profile(far, d) / max(.5 * (profile(r, d.xxx).x + profile(r, d.zzz).x), 1e-6);
        sum += s.rgb * g;
        all += g;
    }
    sum = select(all > .05, sum / max(all, 1e-3), c.rgb);
    RW[pc.dst][id.xy] = float4(sum, c.a);
}
