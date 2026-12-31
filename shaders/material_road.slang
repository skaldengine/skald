#pragma once
#include "material_object.slang"
#include "math.slang"
#include "noise.slang"

float rubber(Scene f, float2 uv, float along) {
    if (f.rubber.map == 0 || abs(uv.x) > f.rubber.half_width) return 0;
    let marks = image(f.rubber.map - 1);
    float y = clamp((uv.x + f.rubber.half_width) / .05, .5, f.rubber.band - .5), sum = 0;
    uint2 size = image_size(f.rubber.map - 1);
    uint wide = size.x, high = size.y;
    for (int k = 0; k < 4; k++) {
        float x = max(uv.y + (k - 1.5) * .25 * along, 0) / .10;
        float row = floor(x / 8192);
        sum += marks.SampleLevel(S_LINEAR, float2(x - row * 8192, row * f.rubber.band + y) / float2(wide, high), 0).x;
    }
    return sum * .25;
}
float stroke(float d, float thin, float px) {
    float wide = max(thin, px * .7);
    return smoothstep(wide + px * .5 + thin * .3, wide - px * .3, abs(d)) * min(thin / wide, 1);
}
static const float2 TAR_SCALE = float2(.55, .30);
static const float TAR_BEND = 1.9, TAR_SWAY = .5, TAR_STEEP = 1.7;
float2 tar_place(float2 uv, float a, float b) { return (uv + (float2(a, b) - .5) * TAR_SWAY) * TAR_SCALE; }
bool tar_near(float n, float thin, float2 px) { return abs(n - .5) < TAR_STEEP * (thin * 1.3 + length(px) * 1.2); }
float tar_line(float3 n, float3 a, float3 b, float thin, float2 px) {
    float2 g = n.yz * TAR_SCALE;
    g += (a.yz * g.x + b.yz * g.y) * (TAR_BEND * TAR_SWAY);
    float off = abs(n.x - .5);
    float2 way = abs(g) + .02;
    float foot = length(px * way) / length(way);
    return stroke(2 * off / (length(g) + sqrt(dot(g, g) + off) + 1e-6), thin, foot * .7);
}
float3 tar_slopes(float2 uv, out float3 a, out float3 b) {
    float3 n = 0;
    a = b = 0;
    [loop]
    for (uint k = 0; k < 3; k++) {
        float2 p = k < 2 ? uv * TAR_BEND : tar_place(uv, b.x, n.x);
        float3 next = vnoise_slope(p, k == 0 ? 3 : k == 1 ? 8 : 31);
        a = b;
        b = n;
        n = next;
    }
    return n;
}
float laid(Scene f, float2 uv, float line_, float along) {
    float streak = vnoise(float3(uv.x * 5.5, uv.y * .035, 41)) * .6 + vnoise(float3(uv.x * 17, uv.y * .08, 43)) * .4;
    return max(saturate(line_ * lerp(.5, 3.4, streak)), rubber(f, uv, along));
}
void road(inout Work w, inout VOut v) {
    const float LANE = 4.1;
    float2 uv = v.uv, px = float2(abs(w.ux.x) + abs(w.uy.x), abs(w.ux.y) + abs(w.uy.y)) + 1e-4;
    float x = uv.x / LANE, lane = floor(x);
    float run = uv.y / 170 + hash31(float3(lane, 3, 1)) * 3, part = floor(run);
    float tone = lerp(.86, 1.12, hash31(float3(lane, part, 7)));
    float wide_ = vnoise(float3(uv * float2(.16, .045), 5)), spots = fbm3(float3(uv * float2(.7, .5), 9), 3);
    tone *= lerp(.72, 1.26, smoothstep(.2, .8, wide_)) * lerp(.80, 1.18, smoothstep(.25, .7, spots));
    float tar = 0, fresh = 0;
    float seam = (x - round(x)) * LANE + (vnoise(float3(uv.y * .7, lane, 2)) - .5) * .03;
    tar = stroke(seam, .009, px.x) * smoothstep(.25, .5, vnoise(float3(uv.y * .11, round(x), 4)));
    tar = max(tar, stroke((run - round(run)) * 170, .014, px.y));
    float2 cell = floor(float2(x, uv.y / 23));
    float h = hash31(float3(cell, 11));
    if (h > .86) {
        float2 size = float2(lerp(.5, 1.5, hash31(float3(cell, 12))), lerp(1.2, 6, hash31(float3(cell, 13))));
        float2 mid = float2(0, (hash31(float3(cell, 14)) - .5) * 8);
        float2 q = abs(float2((frac(x) - .5) * LANE, (frac(uv.y / 23) - .5) * 23) - mid) - size;
        float edge = max(q.x, q.y);
        fresh = smoothstep(max(px.x, .01), -max(px.x, .01), edge) * .8;
        tar = max(tar, stroke(edge, .03, max(px.x, px.y * step(q.x, q.y))) * .9);
    }
    float cracks = FINE ? w.m.paint.coat * smoothstep(.5, .3, px.y) : 0;
    if (cracks > 0) cracks *= smoothstep(.50, .66, vnoise(float3(uv * float2(.12, .05), 21)));
    if (cracks > 0) {
        float thin = lerp(.020, .031, smoothstep(.25, .7, spots));
        float2 q = uv * TAR_BEND, p = tar_place(uv, vnoise(float3(q, 3)), vnoise(float3(q, 8)));
        if (tar_near(vnoise(float3(p, 31)), thin, px)) {
            float3 a, b, n = tar_slopes(uv, a, b);
            tar = max(tar, tar_line(n, a, b, thin, px) * cracks * (1 - fresh));
        }
    }
    w.s.base *= lerp(tone, .70, fresh);
    w.s.base = lerp(w.s.base, float3(.018, .018, .019), tar * .85);
    w.s.rough = lerp(w.s.rough, .66, tar * .8);
    w.s.n = normalize(lerp(w.s.n, w.n, tar * .6));
    v.color.a = laid(w.f, uv, v.color.a * (1 - .5 * fresh), px.y);
}
