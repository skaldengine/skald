// Licht an einem Teilchen: Sonne und Himmel mit je einem Strahl, die Lampen der Umgebung, die stärkste mit Schatten.
#pragma once
#include "cloud_shade.slang"
#include "effect_types.slang"
#include "math.slang"
#include "noise.slang"
#include "rays.slang"

float3 somewhere(inout uint s) {
    float z = rnd(s) * 2 - 1, a = rnd(s) * 6.2832, r = sqrt(max(1 - z * z, 0));
    return float3(r * cos(a), z, r * sin(a));
}
/// Licht einer Lampe ohne Schatten. d: Richtung zu ihr
float3 lamp_at(Light l, float3 p, out float3 d, out float dist) {
    float3 q = l.pos - p;
    float d2 = dot(q, q);
    dist = sqrt(d2);
    d = q / max(dist, 1e-4);
    if (d2 > l.range * l.range) return 0;
    float w = sq(saturate(1 - sq(d2 / (l.range * l.range)))) / (d2 + l.radius * l.radius + .06);
    if (l.cone > 0) w *= smoothstep(l.cone, lerp(l.cone, 1, .35), dot(-d, l.dir));
    return l.color * w;
}
/// r: Radius des Teilchens. first: noch kein Verlauf, an den es anschließen könnte
void light_up(inout Part p, float r, bool first, inout uint s) {
    Frame* f = pc.f;
    float3 o = p.pos + somewhere(s) * r * .5;
    float sun = shadowed(f, o, f->sun_dir, .03, 220, 1) ? 0 : cloud_shade(f, p.pos);
    float3 up = somewhere(s);
    up.y = abs(up.y) + .25;
    float sky = shadowed(f, o, normalize(up), .05, 30, 1) ? 0 : 1;
    float3 sum = 0, way = 0, top_d = 0;
    float3 top = 0;
    float best = 0, top_t = 0;
    for (uint i = 0; i < f->light_count; i++) {
        float3 d;
        float t;
        float3 c = lamp_at(f->lights[i], p.pos, d, t);
        float g = lum(c);
        if (g <= 0) continue;
        sum += c;
        way += d * g;
        if (g > best) {
            best = g;
            top = c;
            top_d = d;
            top_t = t;
        }
    }
    if (best > lum(sum) * .25 && top_t > .5 && shadowed(f, o, top_d, .05, top_t - .4, 1)) {
        sum -= top * .92;
        way -= top_d * best * .92;
    }
    float3 old = half4_of(p.lamp).rgb;
    float2 seen = unpack_u8(p.seen).xy;
    float mix = first ? 1 : .3;
    seen = lerp(first ? float2(sun, lerp(.5, sky, .5)) : seen, float2(sun, sky), first ? 0 : .22);
    p.seen = uint(saturate(seen.x) * 255 + .5) | uint(saturate(seen.y) * 255 + .5) << 8;
    p.lamp = to_half4(float4(lerp(old, sum, mix), 0));
    p.lamp_dir = pack_n(normalize(way + float3(0, 1e-5, 0)));
}
