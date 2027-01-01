#pragma once
#include "cloud_light.slang"

struct Seen {
    float3 l;
    float t;
    float far;
};
void veil(Scene f, float3 d, float tmax, Glow g, inout Seen s) {
    float a, b, H = air(f).cloud_high + 4200;
    if (!shell(f, d, H, a, b)) return;
    float t = a > 0 ? a : b;
    if (t <= 0 || t > min(tmax, 140000)) return;
    float2 q = f.cam.xz + d.xz * t - f.origin.xz;
    float amount = layer(air(f), q).w;
    if (amount <= 0) return;
    float n = map(air(f).plan).SampleLevel(S_REPEAT, (q - air(f).cloud_drift * 2.2) / 31000, 0).b;
    float od = n * amount * .9 / max(abs(d.y), .22) * smoothstep(140000, 60000, t);
    float tr = exp(-od);
    float3 l = key_at(f, H) * (phase_cloud(g.c, .8) * .8 + .035) + g.top * .5;
    s.l += s.t * (1 - tr) * l;
    s.far += s.t * (1 - tr) * t;
    s.t *= tr;
}
#ifndef RASTER
void march_bank(Scene f, float3 d, float tmax, Glow g, float j, inout Seen s) {
    AirView a = air(f);
    float lo = a.bank_y - a.bank_h * 4, hi = a.bank_y + a.bank_h * BANK_TOP, y = f.cam.y;
    float t0 = f.fog_far, t1 = min(tmax, 9000);
    if (d.y > 1e-4) t1 = min(t1, (hi - y) / d.y);
    if (d.y < -1e-4) {
        t0 = max(t0, (hi - y) / d.y);
        t1 = min(t1, (lo - y) / d.y);
    }
    if (y > hi && d.y >= 0 || t1 <= t0) return;
    const int n = 14;
    float r = pow(t1 / t0, 1. / n), t = t0;
    int probe = int(j * 97) % n;
    float seen = 1;
    for (int i = 0; i < n && s.t > .02; i++) {
        float dt = t * (r - 1), m = t + dt * j;
        t += dt;
        float3 p = f.cam + d * m;
        float e = bank_at(f, p);
        if (e <= 0) continue;
        if (i >= probe && probe >= 0) {
            seen = f.sun_dir.y > .01 && !shadowed(f, p, f.sun_dir, 1, 2500, 1) ? 1 : 0;
            probe = -1;
        }
        float od = max(a.bank_y + a.bank_h - p.y, 0) * a.bank * .35 / max(f.sun_dir.y, .1);
        float3 l = f.sun_color * cloud_shade(f, p) * seen
                * (exp(-od) * phase_cloud(g.c, .9) + .35 * exp(-od * .25) * phase_cloud(g.c, .3))
            + f.ambient / PI * .9;
        if (a.flash > 0) {
            float3 q = p - a.flash_pos;
            l += a.flash_color * a.flash * .3 * exp(-length(q) / 1500) / (1 + dot(q, q) / 1.2e5);
        }
        float tr = exp(-e * dt);
        s.l += s.t * (1 - tr) * l;
        s.far += s.t * (1 - tr) * m;
        s.t *= tr;
    }
}
#endif
void march_clouds(Scene f, float3 d, float tmax, Glow g, float j, int most, inout Seen s) {
    AirView a = air(f);
    float a0, a1, b0, b1, t0, t1, y = f.cam.y;
    bool inside = false;
    bool lo = shell(f, d, a.cloud_low, a0, a1), hi = shell(f, d, a.cloud_high, b0, b1);
    if (y < a.cloud_low) {
        t0 = a1;
        t1 = b1;
    } else if (y > a.cloud_high) {
        if (!hi || b0 <= 0) return;
        t0 = b0;
        t1 = lo && a0 > 0 ? a0 : b1;
    } else {
        t0 = 0;
        t1 = min(lo && a0 > 0 ? a0 : b1, 45000);
        inside = true;
    }
    t1 = min(t1, min(tmax, 70000));
    if (t1 <= t0) return;
    float len = t1 - t0, near_ = 1152. / most, grow = 2.25 / most;
    float big = inside ? near_ : max(len / most, 60 + t0 * .004), t = t0 + big * j;
    float small = big * .34, mip = clamp(log2(max(t0, 600) / 5000), 0, 3);
    int calm = 0;
    bool in_ = false;
    float od = 0;
    uint n = 0;
    for (int i = 0; i < most * (inside ? 3 : 2) && t < t1 && s.t > .012; i++) {
        if (inside) {
            big = near_ + t * grow;
            small = big * .34;
            mip = clamp(log2(max(t, 400) / 2600), 0, 3);
        }
        float near = inside ? saturate(1.4 - t / 280) : 0;
        float3 p = f.cam + d * t;
        float h, yy = bent(f, p), form = cloud_form(f, p, yy, mip, h);
        if (!in_) {
            if (form <= 0) {
                t += big;
                continue;
            }
            in_ = true;
            calm = 0;
            t = max(t - big + small, t0);
            continue;
        }
        float den = form > 0 ? cloud_frayed(f, p, yy, form, h, mip * .5, near) : 0;
        if (den > .003) {
            calm = 0;
            float2 q = p.xz - f.origin.xz;
            float e = cloud_ext(a, q, den, h) * lerp(1, .4, near);
            if (!inside || (n++ & 1) == 0) od = depth_to_sun(f, p, yy, s.t > .35 ? 5 : 3, lerp(34, 18, near));
            float3 l = cloud_glow(f, g, p, od, h, den);
            float tr = exp(-e * small);
            s.l += s.t * (1 - tr) * l;
            s.far += s.t * (1 - tr) * t;
            s.t *= tr;
        } else if (++calm > 5)
            in_ = false;
        t += small;
    }
    float full = saturate((s.t - .012) / .988), k = (1 - full) / max(1 - s.t, 1e-4);
    s.l *= k;
    s.far *= k;
    s.t = full;
}
Seen look_up(Scene f, float3 d, float tmax, float j, int most) {
    Seen s = { float3(0), 1, 0 };
    Glow g = glow_of(f, d);
#ifndef RASTER
    if (air(f).bank > 0) march_bank(f, d, tmax, g, j, s);
#endif
    if (max(air(f).cloud_a.x, air(f).cloud_b.x) > NO_CLOUD) march_clouds(f, d, tmax, g, j, most, s);
    if (tmax > 20000 && s.t > .02) veil(f, d, tmax, g, s);
    s.far = s.t < .999 ? s.far / (1 - s.t) : tmax;
    return s;
}
