// Mehr Aussehen für Teilchen: Mündungsfeuer, Glitzern, Glassplitter, Papier, Blasen.
#pragma once
#include "effect_look.slang"

float3 to_eye(Look v) {
    float4 p = mul(pc.f->inv_vp, float4(v.pos.xy * pc.f->res_inv * 2 - 1, 1e-3, 1));
    return normalize(pc.f->cam - p.xyz / p.w);
}
/// Kurzer Blitz: ein heller Kern und ungleiche Zacken
float4 flash(Look v) {
    float r = length(v.uv), gap = room(v);
    if (r > 1 || gap < -v.size * .5) discard;
    float a = atan2(v.uv.y, v.uv.x), s = v.k.y * 97;
    float ray = pow(abs(cos(a * 2.5 + s)), 7) * (.55 + .45 * sin(a * 3 + s * 1.7));
    ray = max(ray, pow(abs(cos(a * 3.5 + s * 2.3)), 14) * (.6 + .4 * sin(a * 2 + s)));
    float rough = fbm3(float3(v.uv * 3.2, s), 3);
    float reach = .30 + .66 * ray;
    float body = saturate(1 - r / reach) * lerp(.55, 1.35, rough), core = pow(saturate(1 - r * 2.6), 2);
    float hot = body * body * 1.6 + core * 2.2;
    float3 c = v.color.rgb;
    c = lerp(c * float3(1, .55, .30), c + lum(c) * .35, saturate(hot));
    float k = hot * saturate(v.color.a) * saturate(gap / max(v.size * .5, .02) + 1);
    return float4(c * k, saturate(body * .35) * saturate(v.color.a));
}
/// Vierzackiger Glanzpunkt, der aufblitzt
float4 star(Look v) {
    if (room(v) < 0) discard;
    float2 u = abs(v.uv);
    float t = .55 + .45 * sin(pc.f->time * lerp(5, 11, v.k.y) + v.k.y * 60);
    float a = saturate(.018 / (u.x * u.y * 6 + .012) - .16) * pow(saturate(1 - max(u.x, u.y)), 1.6);
    a = a * lerp(.35, 1, t) + pow(saturate(1 - length(v.uv) * 2.4), 3);
    a *= saturate(v.color.a);
    if (a < .003) discard;
    return float4(lerp(v.color.rgb, float3(lum(v.color.rgb) * 1.4), saturate(a - .5)) * a, 0);
}
/// Dünnes, durchsichtiges Bruchstück mit heller Kante, das beim Drehen aufblitzt
float4 shard(Look v) {
    if (room(v) < -.01) discard;
    float s = v.k.y * 40, e = 1e3;
    for (uint i = 0; i < 4; i++) {
        float a = s + i * 1.5708 + (hash1(s + i * 3.7) - .5) * 1.3;
        e = min(e, lerp(.28, .72, hash1(s * 1.3 + i * 5.1 + 7)) - dot(v.uv, float2(cos(a), sin(a))));
    }
    if (e < 0) discard;
    float3 n = normalize(v.key_dir), eye = to_eye(v);
    if (dot(n, eye) < 0) n = -n;
    float rim = smoothstep(.10, .0, e), graze = pow(1 - saturate(dot(n, eye)), 4);
    float3 h = normalize(eye + pc.f->sun_dir), hl = normalize(eye + v.lamp_dir);
    float3 c = v.sun * (pow(saturate(dot(n, h)), 90) * 9 + rim * .10) + v.sky * (.10 + rim * .9 + graze * .8);
    c += v.lamp * (pow(saturate(dot(n, hl)), 60) * 5 + rim * .12);
    float a = saturate(v.color.a) * saturate(.16 + rim * .5 + graze * .5);
    return float4(v.color.rgb * c * saturate(v.color.a), a);
}
/// Schnipsel aus Papier oder Folie
float4 paper(Look v) {
    if (room(v) < -.01) discard;
    float2 u = abs(v.uv);
    if (max(u.x * lerp(1.1, 2.1, frac(v.k.y * 7)), u.y) > .92) discard;
    float3 n = normalize(v.key_dir), eye = to_eye(v);
    if (dot(n, eye) < 0) n = -n;
    float s = dot(n, pc.f->sun_dir), l = dot(n, v.lamp_dir);
    float3 c = v.sun * (saturate(s) * .30 + saturate(-s) * .10) + v.lamp * (saturate(l) * .3 + saturate(-l) * .1);
    c += v.sky * .85 + v.sun * pow(saturate(dot(n, normalize(eye + pc.f->sun_dir))), 30) * .5;
    float a = saturate(v.color.a);
    return float4(v.color.rgb * lerp(float3(1), c, saturate(v.lit)) * a, a);
}
/// Luftblase: fast nur Rand und zwei Lichter
float4 bubble(Look v) {
    float r = length(v.uv);
    if (r > 1 || room(v) < 0) discard;
    float3 n = float3(v.uv, sqrt(max(1 - r * r, 0)));
    float rim = pow(r, 5) * smoothstep(1, .93, r);
    float a = saturate(v.color.a);
    float3 c = v.sun * (pow(saturate(dot(n, normalize(v.key_dir + float3(0, 0, 1)))), 80) * 3 + rim * .12);
    c += v.lamp * (pow(saturate(dot(n, normalize(v.lamp_dir + float3(0, 0, 1)))), 50) * 2 + rim * .12) + v.sky * rim;
    c += v.sky * .25 * pow(saturate(dot(n, normalize(float3(.3, -.75, .4)))), 6);
    return float4(v.color.rgb * c * a, rim * .4 * a);
}
float4 more_of(Look v) {
    switch (uint(v.k.x + .5)) {
    case L_FLASH: return flash(v);
    case L_STAR: return star(v);
    case L_SHARD: return shard(v);
    case L_PAPER: return paper(v);
    default: return bubble(v);
    }
}
