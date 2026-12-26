#pragma once
#include "air.slang"

static const float DOME = 512;

bool dome_whole(Scene f) { return air(f).dome_share >> 31 != 0; }
float dome_height(Scene f) {
    AirView a = air(f);
    float h = lerp(a.cloud_low, a.cloud_high, .4) - f.cam.y;
    return h < 0 ? min(h, -300) : max(h, 300);
}
float3 dome_turned(Scene f, float3 d, float2 by) {
    d.xz += by * (d.y / dome_height(f));
    return normalize(d);
}
float2 dome_uv(Scene f, float3 d) {
    float2 e;
    if (dome_whole(f)) {
        e = oct_enc(d.xzy);
    } else {
        float2 p = d.xz / max(abs(d.x) + abs(d.z) + max(d.y, 0), 1e-4);
        e = float2(p.x + p.y, p.x - p.y);
    }
    return clamp(e * .5 + .5, .5 / DOME, 1 - .5 / DOME);
}
float3 dome_dir(Scene f, float2 uv) {
    float2 e = uv * 2 - 1;
    if (dome_whole(f)) return oct_dec(e).xzy;
    float2 p = float2(e.x + e.y, e.x - e.y) * .5;
    return normalize(float3(p.x, 1 - abs(p.x) - abs(p.y), p.y));
}

float4 dome_at(Scene f, float3 d) {
    AirView a = air(f);
    float3 was = dome_turned(f, d, float2(a.dome_x, a.dome_y)), now = dome_turned(f, d, a.dome_now);
    float4 s = lerp(map(a.clouds).SampleLevel(S_LINEAR, dome_uv(f, was), 0),
        map(a.cloud_info).SampleLevel(S_LINEAR, dome_uv(f, now), 0), float(a.dome_share & 0xffff) / 65535);
    if (a.flash > 0 && abs(d.y) > .01) {
        float3 q = f.cam + d * max(dome_height(f) / d.y, 0) - a.flash_pos;
        float r2 = dot(q, q);
        s.rgb += (1 - s.a) * a.flash_color * a.flash * exp(-sqrt(r2) / 900) / (1 + r2 / 1.2e5);
    }
    return dome_whole(f) ? s : lerp(float4(0, 0, 0, 1), s, smoothstep(-.05, 0, d.y));
}
