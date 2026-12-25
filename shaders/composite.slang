// Zusammenführen: Licht × Material, Himmel, Feuer, Nebel. Himmelskarte und Volumennebel sind eigene Teile.
#include "air_compose.slang"
#include "composite_debug.slang"
#include "composite_fabric.slang"
#include "composite_fire.slang"
#include "composite_fog.slang"
#include "composite_paint.slang"
#include "composite_sky.slang"
#include "composite_surface.slang"
#include "composite_types.slang"
#include "lamp_seen.slang"
#include "fog_beyond.slang"
#include "mask.slang"
#include "sky.slang"
#include "view.slang"
#ifdef OWN_LIGHT
#include "own_light_step.slang"
#endif

/// Himmel hinter allem, mit Sonnen- oder Mondscheibe
float3 backdrop(Frame* f, float3 d) {
    if ((f->air->on & AIR_SKY) != 0) return (sky_air(f, d) + sky_behind(f, d)) * f->sky_intensity * f->sky_look;
    float3 c = sky_full(f, d, true) * f->sky_look;
    float s = dot(d, f->sun_dir);
    if (s > .9994 && f->sun_disc > 0) {
        float r = saturate((s - .9994) / .0006);
        float cr = f->moon != 0 ? lerp(.22, 1, smoothstep(.34, .60, fbm3(d * 70, 5))) : 1;
        c += f->sun_color * smoothstep(0, .10, r) * cr * (f->moon != 0 ? .85 : 14) * f->sun_disc;
    }
    return c;
}

/// Bewegung dieses Bildpunkts, wenn er zeigt, was im letzten Bild an der Stelle old lag
void moved(Frame* f, int2 px, float2 uv, float3 old) {
    float4 q = mul(f->vp_prev, float4(old, 1));
    if (q.w > 0) RW[pc.motion][px] = float4((q.xy / q.w - (uv * 2 - 1 - f->jitter * 2 * f->res_inv)) * .5, 0, 0);
}

[shader("compute")] [numthreads(8, 8, 1)]
void composite(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    int2 px = int2(id.xy);
    if (any(float2(px) >= f->res)) return;
    float2 uv = (float2(px) + .5) * f->res_inv;
    float z = T2[pc.depth].Load(int3(px, 0)).x;
    float3 d = ray_dir(f, uv);
    float3 c;
    float t;
    if (z <= 0) {
        c = backdrop(f, d);
        t = 1e4;
    } else {
        float3 p = world_of(f, uv, z);
        t = length(p - f->cam);
        Pixel s = pixel_at(px, p, d);
        float3 e = T2[pc.emissive].Load(int3(px, 0)).rgb;
        if (is_kind(s.special, K_FUR))
            c = fur(f, s, normalize(e * 2 - 1));
        else if (is_kind(s.special, K_PAINT))
            c = paint(f, s, e);
        else if (is_fabric(s.special))
            c = fabric(f, s, e);
        else
            c = (s.special > .01 && s.special < .08
                        ? flesh(f, s, oct_dec(T2[pc.normal].Load(int3(px, 0)).zw * 2 - 1), px)
                        : surface(f, s))
                + e;
#ifdef OWN_LIGHT
        c = own_lit(f, s, e, c, px, t);
#endif
    }
    float vz = z <= 0 ? f->fog_far : f->near / z;
    Light l;
    float3 shine;
    bool lamp = f->lamps->shown_n > 0 && lamp_seen(f, f->cam, d, t, shine, l);
    if (lamp) {
        c = lamp_back(l, d) ? f->ambient * .02 : shine;
        vz = -dot(d, float3(f->view[2].xyz)) * t;
        moved(f, px, uv, f->cam + d * t);
    }
    // Eine Wolke zieht anders durchs Bild als der Himmel oder der Berg hinter ihr
    float2 cloud = through_air(f, uv, d, t, c);
    float reach = z <= 0 ? 9000 : t;
    if (cloud.y > 0) {
        float3 way = float3(f->air->cloud_move.x, 0, f->air->cloud_move.y) * f->dt;
        if (cloud.y > .5) moved(f, px, uv, f->cam + d * cloud.x - way);
        // Nebel nur bis zur Wolke, was dahinter liegt, verdeckt sie
        reach = lerp(reach, min(reach, cloud.x), cloud.y);
        vz = lerp(vz, min(vz, -dot(d, float3(f->view[2].xyz)) * cloud.x), cloud.y);
    }
    fog_beyond(f, d, f->fog_far, reach, c);
    float2 j = blue2(f, id.xy, 6);
    float3 plain = c;
    for (uint k = 0; k < f->fires_n; k++) fire(f, k, f->cam, d, t, j.x, c);
    // Die Strahlen durch das Feuer beginnen in jedem Bild anderswo. Zählte hier fast nur das neue Bild, bliebe das als
    // Körnung stehen
    RW[pc.out_mask][px] = float4(min(changed(plain, c), .35), 0, 0, 0);
    float4 fg = T3[pc.fog].SampleLevel(
        S_LINEAR, float3(uv + (j - .5) / float2(pc.fog_size.xy) * .8, z_slice(vz) - .5 / pc.fog_size.z), 0);
    // In der Ferne zeigt der Nebel den Himmel, vor dem die Berge stehen
    float fade = z > 0 && f->fog_fade > 0 ? smoothstep(.15, 1, t / f->fog_fade) : 0;
    float3 sky = fade > 0 ? sky_full(f, normalize(float3(d.x, max(d.y, .01), d.z)), false) * f->sky_look : float3(0);
    fg.rgb = lerp(fg.rgb, sky * (1 - fg.a), fade);
    c = lerp(c, c * fg.a + fg.rgb, z <= 0 && !lamp ? f->fog_sky : 1);
    // Jenseits des Volumens: Luftperspektive
    float k = z <= 0 && !lamp || (f->air->on & AIR_SKY) != 0 ? 0 : 1 - exp(-haze_depth(f, d, t));
    float3 air = sky_base(f, normalize(float3(d.x, max(d.y, .02), d.z))) * .8 * f->sky_look;
    c = lerp(c, lerp(lerp(air, f->fog_color, f->fog_own), sky, fade), k);
    if (f->debug > 0 && (f->debug < 8 || f->debug > 10)) c = inspect(f, px, z, d, t);
    RW[pc.out_hdr][px] = float4(select(isfinite(c), max(c, 0), float3(0)), lamp ? 0 : 1);
}
