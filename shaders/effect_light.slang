// Licht an einem Teilchen: Sonne und Himmel mit je einem Strahl, die Lampen der Umgebung, die stärkste mit Schatten.
#pragma once
#include "cloud_shade.slang"
#include "effect_types.slang"
#include "lights.slang"
#include "math.slang"
#include "noise.slang"
#include "rays.slang"

float3 somewhere(inout uint s) {
    float z = rnd(s) * 2 - 1, a = rnd(s) * 6.2832, r = sqrt(max(1 - z * z, 0));
    return float3(r * cos(a), z, r * sin(a));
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
    Draw lot = Draw(cell_at(f, p.pos), 8, rnd(s));
    uint id;
    float w;
    while (lot.next(f->lamps, id, w)) {
        Light l = f->lights[id];
        Ray2Lamp q = to_lamp(l, p.pos, any_centre(l));
        float3 c = q.e * w;
        float g = lum(c);
        if (g <= 0) continue;
        sum += c;
        way += q.dir * g;
        if (g > best) {
            best = g;
            top = c;
            top_d = q.dir;
            top_t = (l.flags & LF_BARE) != 0 ? 0 : q.free;
        }
    }
    if (best > lum(sum) * .25 && top_t > .5 && shadowed(f, o, top_d, .05, top_t - .1, 1)) {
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
