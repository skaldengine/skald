#pragma once
#include "cloud_density.slang"
#include "cloud_shade.slang"

[ForceInline] float2 dark_place(Scene f, uint2 id) {
    AirView a = air(f);
    const int m = SHADE_CELLS;
    float cell = a.shade_size / m;
    int2 mid = int2(round((a.shade_center - f.origin.xz) / cell)), k = int2(id) - mid + m / 2;
    return (float2(mid + ((k % m) + m) % m - m / 2) + .5) * cell + f.origin.xz;
}
[ForceInline] float4 cloud_dark(Scene f, float2 u) {
    AirView a = air(f);
    float3 l = float3(f.sun_dir.x, max(f.sun_dir.y, .06), f.sun_dir.z);
    float3 p0 = float3(u.x, 0, u.y);
    float4 od = 0;
    const int n = 12;
    float dy = (a.cloud_high - a.cloud_low) / n;
    for (int i = 0; i < n; i++) {
        float y = a.cloud_low + (i + .5) * dy;
        float3 p = p0 + l * (y / l.y);
        float h, form = cloud_form(f, p, y, 1, h);
        float4 above = step(float4(0, 3, 6, 9), float(i));
        od += above * cloud_ext(a, p.xz - f.origin.xz, form * form, h) * dy / max(l.y, .25);
    }
    return exp(-od * .55);
}
