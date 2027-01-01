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
#include "mirror_way.slang"
#include "mirrored.slang"
#include "sky.slang"
#include "view.slang"
#ifdef OWN_LIGHT
#include "own_light_step.slang"
#endif

float3 backdrop(Frame* f, float3 d) {
    if ((f->air->on & AIR_SKY) != 0) return (sky_air(f, d) + sky_behind(f, d)) * f->sky_intensity * f->sky_look;
    return sky_in_view(f, d);
}

bool drawn_on(Frame* f, Pixel s, int2 px) {
    float bright = max(s.albedo.r, max(s.albedo.g, s.albedo.b));
    for (int y = -2; y <= 2; y++)
        for (int x = -2; x <= 2; x++) {
            if (x * x + y * y > 5 || (x == 0 && y == 0)) continue;
            int2 q = clamp(px + int2(x, y), int2(0), int2(f->res) - 1);
            float3 a = T2[pc.albedo].Load(int3(q, 0)).rgb, by = abs(a - s.albedo);
            if (max(by.r, max(by.g, by.b)) > .01 + .25 * max(bright, max(a.r, max(a.g, a.b)))) return true;
            if (dot(oct_dec(T2[pc.normal].Load(int3(q, 0)).xy * 2 - 1), s.n) < .9) return true;
        }
    return false;
}
Around images_at(Frame* f, int2 px) {
    Around a = NOTHING;
    for (int i = 0; i < 9; i++) {
        int k = (i + 4) % 9;
        int3 q = int3(clamp(px + int2(k % 3, k / 3) - 1, int2(0), int2(f->res) - 1), 0);
        float4 seen = T2[pc.spec].Load(q);
        if (seen.a < 0) a.add(seen.rgb, T2[pc.more].Load(q), T2[pc.sun].Load(q).x);
    }
    return a;
}
float mirror_share(Frame* f, Pixel s, int2 px, float z, float3 c, float3 light) {
    if (is_kind(s.special, K_FUR)) return 0;
    float3 f0 = is_paint(s.special) ? float3(coat_of(s.special).f0) : lerp(float3(.04), s.albedo, s.metal);
    float3 back = env_brdf(f0, s.rough, max(dot(s.n, s.v), .02));
    float own = lum(s.spec * back), most = lum(light * back), part = most / max(lum(c) - own + most, 1e-5);
    float3 n = oct_dec(T2[pc.normal].Load(int3(px, 0)).zw * 2 - 1);
    if (part < .05 || !unbroken(pc.normal, pc.depth, px, int2(f->res) - 1, n, z)) return 0;
    if (drawn_on(f, s, px)) return 0;
    return smoothstep(.05, .35, part);
}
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
    float t, fleeting = 0, rides = 0;
    if (z <= 0) {
        c = backdrop(f, d);
        t = SKY_FAR;
    } else {
        float3 p = world_of(f, uv, z);
        t = length(p - f->cam);
        Pixel s = pixel_at(px, p, d);
        float frames = frames_mirrored(f, p, uv, rw_load(pc.motion, id.xy).xy, s.rough);
        float3 e = T2[pc.emissive].Load(int3(px, 0)).rgb;
        if (is_kind(s.special, K_FUR))
            c = fur(f, s, normalize(e * 2 - 1));
        else if (is_paint(s.special))
            c = paint(f, s, e);
        else if (is_fabric(s.special))
            c = fabric(f, s, e);
        else
            c = (s.special > .01 && s.special < .08
                        ? flesh(f, s, oct_dec(T2[pc.normal].Load(int3(px, 0)).zw * 2 - 1), px)
                        : surface(f, s))
                + e;
        if (frames < LONG) {
            bool far = T2[pc.spec].Load(int3(px, 0)).a < 0;
            Around a = NOTHING;
            if (far) a = images_at(f, px);
            float share = a.shaded() ? 0 : mirror_share(f, s, px, z, c, far ? a.light : s.spec);
            fleeting = hurry(frames, share);
            if (far && share > .1) {
                rides = RIDES;
                RW[pc.motion][px] = float4(rw_load(pc.motion, px).xy, a.way);
                RW[pc.out_more][px] = TOLD;
            }
        }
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
    bool sky = z <= 0 && !lamp;
    float2 cloud = through_air(f, uv, d, t, sky, c);
    float reach = sky ? 9000 : t;
    if (cloud.y > 0) {
        float3 way = float3(f->air->cloud_move.x, 0, f->air->cloud_move.y) * f->dt;
        if (cloud.y > .5) moved(f, px, uv, f->cam + d * cloud.x - way);
        reach = lerp(reach, min(reach, cloud.x), cloud.y);
        vz = lerp(vz, min(vz, -dot(d, float3(f->view[2].xyz)) * cloud.x), cloud.y);
    }
    fog_beyond(f, d, f->fog_far, reach, c);
    float2 j = blue2(f, id.xy, 6);
    float3 plain = c;
    for (uint k = 0; k < f->fires_n; k++) fire(f, k, f->cam, d, t, j.x, c);
    float burns = min(changed(plain, c), .35);
    RW[pc.out_mask][px] = float4(burns < RIDES * 1.5 ? rides : burns, fleeting, 0, 0);
    float4 fg = T3[pc.fog].SampleLevel(
        S_LINEAR, float3(uv + (j - .5) / float2(pc.fog_size.xy) * .8, z_slice(vz) - .5 / pc.fog_size.z), 0);
    float fade = !sky && f->fog_fade > 0 ? smoothstep(.15, 1, t / f->fog_fade) : 0;
    float3 heaven = fade > 0 ? sky_full(f, normalize(float3(d.x, max(d.y, .01), d.z)), false) * f->sky_look : float3(0);
    fg.rgb = lerp(fg.rgb, heaven * (1 - fg.a), fade);
    c = lerp(c, c * fg.a + fg.rgb, sky ? f->fog_sky : 1);
    float k = sky || (f->air->on & AIR_SKY) != 0 ? 0 : 1 - exp(-haze_depth(f, d, t));
    float3 air = sky_base(f, normalize(float3(d.x, max(d.y, .02), d.z))) * .8 * f->sky_look;
    c = lerp(c, lerp(lerp(air, f->fog_color, f->fog_own), heaven, fade), k);
    if (f->debug > 0 && (f->debug < 8 || f->debug > 10)) c = inspect(f, px, z, d, t);
    RW[pc.out_hdr][px] = float4(select(isfinite(c), max(c, 0), float3(0)), lamp ? 0 : 1);
}
