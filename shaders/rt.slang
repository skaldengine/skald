// Licht per Raytracing: weiche Schatten, indirektes Licht und Spiegelungen. Ein Strahl pro Pixel und Art,
// den Rest erledigt das Entrauschen.
#ifndef WITH_CLEAR
#define NO_CLEAR
#endif
#include "rt_parts.slang"
#include "rt_sure.slang"

#ifndef WITH_CLEAR
[shader("compute")] [numthreads(8, 8, 1)]
void lighting(uint3 id: SV_DispatchThreadID) { light_at(id); }
#endif
/// Ein Bildpunkt. Mit eigener Strahlen-Pipeline ruft ihn rt_rays.slang
void light_at(uint3 id) {
    Frame* f = pc.f;
    if (any(float2(id.xy) >= f->res)) return;
    PREV_HDR = pc.prev_hdr;
    PREV_DEPTH = pc.prev_depth;
    Lit s;
    if (!lit_at(f, id.xy, s)) {
        write_light(id.xy, 0, 0, 1);
        return;
    }
    uint r = seed_of(id.xy, f->number, 0);
    if (write_flesh(f, s, id.xy, r)) return;
    float sun;
    if (!sun_sure(f, s, id.xy, sun)) sun = sun_ray(f, s, id.xy);
    float3 diff = 0, spec = 0;
    float hd = 0;
    lamp_ray(f, s, id.xy, r, diff, spec);
    if (pc.quality > 0) {
        float4 c = indirect_ray(f, s, blue2(f, id.xy, 2), f->reach.x, r);
        diff += c.rgb;
        hd = c.a;
    } else
        diff += plain_ambient(f, s, r);
    // Spiegelungen: nur wo man sie sieht
    if (pc.quality > 0 && mirrors(f, s))
        spec += mirror_ray(f, s, blue2(f, id.xy, 3), f->reach.y, r);
    else
        spec += plain_mirror(f, s, diff);
    write_light(id.xy, float4(diff, hd), spec, sun);
}
