#pragma once
#include "surface_light.slang"

float3 paint(Scene f, Pixel s, float3 e) {
    float nv = max(dot(s.n, s.v), .02), nl = dot(s.n, f.sun_dir);
    float3 fn = oct_dec(e.xy * 2 - 1);
    float base_a = max(s.sss * s.sss, .02), coat_a = sq(s.rough);
    Coat coat = coat_of(s.special);
    if (coat.least < .010) coat_a += f.sun_radius * .5;
    coat_a = max(coat_a, coat.least);
    float3 f0 = coat.f0;
    float through = 1 - f_schlick(f0, nv).x;
    float up = reflect(-s.v, fn).y - reflect(-s.v, s.n).y;
    float3 c = s.albedo * s.diff * lerp(float3(s.ao), float3(1), s.albedo * .45 * (1 - s.ao)) * through
        * (1 + e.z * clamp(up * 2.2, -.65, 1.4));
    float so = saturate(pow(nv + s.ao, exp2(-16 * s.rough - 1)) - 1 + s.ao);
    c += s.spec * env_brdf(f0, s.rough, nv) * so;
    if (nl <= 0) return c;
    float3 sun = f.sun_color * s.sun * nl * saturate(nl * 1.35 + 2.1 * s.ao * s.ao - 1);
    float3 h = normalize(s.v + f.sun_dir);
    float nh = saturate(dot(s.n, h));
    float soft = d_ggx(nh, base_a), glint = min(d_ggx(saturate(dot(fn, h)), .07), 40);
    float metal = lerp(soft, glint, e.z) * v_smith(nv, nl, base_a);
    c += s.albedo * sun * lerp(1 / PI, metal, s.metal) * through * (1 - f_schlick(f0, nl).x);
    return c + sun * d_ggx(nh, coat_a) * v_smith(nv, nl, coat_a) * f_schlick(f0, dot(s.v, h));
}
