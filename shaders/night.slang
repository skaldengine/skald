#pragma once
#include "air.slang"
#include "noise.slang"

float3 to_stars(AirView a, float3 d) { return float3(dot(d, a.star_x), dot(d, a.star_y), dot(d, a.star_z)); }

float3 milky_way(Scene f, float3 d) {
    AirView a = air(f);
    float3 e = to_stars(a, d);
    static const float3 pol = float3(-.8676, -.1981, .4560), middle = float3(-.0549, -.8734, -.4838);
    float b = asin(clamp(dot(e, pol), -1, 1));
#ifdef RASTER
    if (abs(b) > .6) return 0;
#endif
    float c = dot(normalize(e - pol * dot(e, pol)), middle);
    float core = pow(saturate(c * .5 + .5), 5);
    float wide = lerp(.13, .24, core);
    float clouds = fbm3(e * 5.5 + 3, 5), fine = fbm3(e * 19 + 9, 4);
    float band = exp(-sq((b + (clouds - .5) * .10) / wide)) * (.30 + 1.25 * core) * (.45 + 1.1 * clouds * fine * 2);
    float dust = smoothstep(.40, .62, fbm3(e * float3(8, 8, 8) + 21, 5)) * exp(-sq((b - .015) / .075));
    band *= 1 - .86 * dust * (.35 + .65 * core);
    float3 tone = lerp(float3(.62, .74, 1), float3(1, .82, .62), saturate(core * 1.3 - dust * .2));
    float3 q = floor(e * 620);
    float grain = pow(hash31(q), 40) * 1.6;
    return tone * band * (.9 + grain);
}
float moon_face(float3 n) {
    float sea = smoothstep(.40, .60, fbm3(n * 2.1 + float3(4.2, 1.7, 9.1), 5));
    float beam = fbm3(n * 11 + 5, 4);
    return lerp(1.05, .50, sea) * (.72 + .56 * beam);
}
float3 moon_disc(Scene f, float3 d, out float w) {
    AirView a = air(f);
    float3 t, b;
    basis(a.moon_dir, t, b);
    float2 q = float2(dot(d, t), dot(d, b)) / a.moon_size;
    float r = length(q);
    w = dot(d, a.moon_dir) > 0 ? smoothstep(1.03, .97, r) : 0;
    if (w <= 0) return 0;
    float z = sqrt(max(1 - r * r, 0));
    float3 n = t * q.x + b * q.y - a.moon_dir * z;
    float bright = smoothstep(-.02, .16, dot(n, a.sun_dir)) * .92 + .012;
    float3 e = to_stars(a, n);
    return float3(1, .96, .88) * bright * moon_face(e) * lerp(.42, 5.5, a.night) * w;
}
float haze_ahead(Scene f) {
    float y = max(air(f).sun_dir.y, 0), share = max(air(f).haze - 1, 0) * exp(-(eye_r(f) - GROUND_R) / 1.2);
    return share * 2.4 / (y + sqrt(y * y + 4.8e-4));
}
float haze_veil(Scene f) { return lerp(.72, 1, exp(-.3 * haze_ahead(f))); }
float narrow_lobe(float c) {
    const float g = .96, k = (1 - g * g) / (4 * PI);
    return k * max(pow(1 + g * g - 2 * g * min(c, 1), -1.5) - pow(1 + g * g - 1.8 * g, -1.5), 0);
}
float3 sun_aureole(Scene f, float3 d, float3 light) {
    float r = eye_r(f), horizon = -sqrt(max(1 - sq(GROUND_R / r), 0));
    float seen = saturate(f.sun_disc) * smoothstep(-.0055, .0055, d.y - horizon);
    return light * (2e-3 * haze_ahead(f) * narrow_lobe(dot(d, air(f).sun_dir)) * seen);
}
bool sun_shows(Scene f) { return dot(air(f).sun_dir, f.sun_dir) > .999; }
float sun_far(Scene f, float3 d) { return length(d - air(f).sun_dir) / max(f.sun_radius, 1e-4); }
float3 sun_arriving(Scene f, float3 d) { return air(f).sun_light * light_through(air(f), eye_r(f), d.y); }
float3 sun_bright(Scene f, float3 light) { return light * 45 * f.sun_disc; }
float3 sun_disc(Scene f, float3 light, float c) {
    float3 rim = pow(float3(max(1 - c * c, 1e-3)), float3(.20, .27, .36));
    return sun_bright(f, light) * rim * smoothstep(1.04, .96, c);
}
float3 sun_disc(Scene f, float3 d) {
    float c = sun_far(f, d);
    if (c > 1.4 || f.sun_disc <= 0) return 0;
    return sun_disc(f, sun_arriving(f, d), c);
}
float3 sky_behind(Scene f, float3 d) {
    AirView a = air(f);
    if (d.y < -.05) return 0;
    float3 tr = map(a.trans).SampleLevel(S_LINEAR, trans_uv(eye_r(f), d.y), 0).rgb;
    float w;
    float3 c = moon_disc(f, d, w);
    if (a.stars > .001) c += milky_way(f, d) * a.stars * .020 * (1 - w);
    c = c * tr + (sun_shows(f) ? sun_disc(f, d) : float3(0));
    if (a.haze <= 1 || dot(d, a.sun_dir) <= .9) return c;
    return c + sun_aureole(f, d, a.sun_light * light_through(a, eye_r(f), a.sun_dir.y));
}
