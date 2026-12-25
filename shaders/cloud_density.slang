#pragma once
#include "air.slang"
#include "noise.slang"

static const float EARTH = 6.36e6;
static const float CLOUD_EXT = .055;
static const float PLAN_SIZE = 26000, BIG_SIZE = 4600, FINE_SIZE = 540;

float bent(Frame* f, float3 p) {
    float2 q = p.xz - f->cam.xz;
    return p.y + dot(q, q) / (2 * EARTH);
}
bool shell(Frame* f, float3 d, float h, out float a, out float b) {
    float k = (1 - d.y * d.y) / (2 * EARTH), c = f->cam.y - h;
    a = b = 0;
    if (k < 1e-12) {
        a = b = -c / d.y;
        return true;
    }
    float q = d.y * d.y - 4 * k * c;
    if (q < 0) return false;
    float s = sqrt(q), m = -.5 * (d.y + (d.y >= 0 ? s : -s));
    float t0 = m / k, t1 = abs(m) > 1e-9 ? c / m : 0;
    a = min(t0, t1);
    b = max(t0, t1);
    return true;
}

float4 layer(Air* a, float2 q) {
    float k = smoothstep(-a->front_width, a->front_width, a->front.z - dot(q, a->front.xy));
    return lerp(a->cloud_a, a->cloud_b, k);
}
float remap(float x, float a, float b) { return saturate((x - a) / (b - a)); }
float profile(float h, float sort) {
    float sheet = remap(h, 0, .06) * remap(h, .30, .14);
    float heap = remap(h, 0, .08) * remap(h, .72, .22);
    float tower = remap(h, 0, .05) * remap(h, 1, .78);
    return sort < .5 ? lerp(sheet, heap, sort * 2) : lerp(heap, tower, sort * 2 - 1);
}

float cloud_form(Frame* f, float3 p, float y, float mip, out float h) {
    Air* a = f->air;
    h = (y - a->cloud_low) / (a->cloud_high - a->cloud_low);
    if (h <= 0 || h >= 1) return 0;
    float2 q = p.xz - f->origin.xz;
    float4 w = layer(a, q);
    if (w.x <= .01) return 0;
    float2 blown = q - a->cloud_drift - a->cloud_lean * h;
    float4 plan = T2[a->plan].SampleLevel(S_REPEAT, blown / PLAN_SIZE, 0);
    float room = max(remap(plan.r, .80 - w.x * .74, 1.02 - w.x * .62), saturate(w.x * 5 - 3.6) * .65);
    if (room <= .01) return 0;
    float sort = saturate(w.y + (plan.g - .5) * .5 * (1 - abs(w.y * 2 - 1)));
    float prof = profile(h / lerp(.55 + .45 * room, 1, saturate(w.x * 1.6 - .8)), sort);
    if (prof <= .01) return 0;
    float4 n = T3[a->noise].SampleLevel(S_REPEAT, float3(blown.x, y * 1.15, blown.y) / BIG_SIZE, mip);
    float tangle = n.g * .625 + n.b * .25 + n.a * .125;
    float d = remap(n.r, .92 * (1 - tangle) - .05, 1);
    float full = saturate(room * lerp(.62, 1.05, saturate(w.x)));
    d = lerp(d, .5 + .5 * d, saturate(w.x * 2.2 - 1.2) * (1 - sort * .55));
    return remap(d * prof, 1 - full, 1) * full;
}
float cloud_frayed(Frame* f, float3 p, float y, float form, float h, float mip, float near = 0) {
    Air* a = f->air;
    float2 q = p.xz - f->origin.xz - a->cloud_drift * 1.06;
    float4 n = T3[a->fine].SampleLevel(S_REPEAT, float3(q.x, y - f->time * 1.5, q.y) / FINE_SIZE, mip);
    float k = n.r * .625 + n.g * .25 + n.b * .125;
    if (mip < 1) {
        float3 u = float3(q.x, y - f->time * 2.5, q.y) / (FINE_SIZE * .23) + .37;
        float4 m = T3[a->fine].SampleLevel(S_REPEAT, u, mip);
        k += (m.r * .6 + m.g * .4 - .42) * .55 * (1 - mip);
    }
    if (near > 0) {
        float3 u = float3(q.x, (y - f->time * 1.2) * .8, q.y) / (FINE_SIZE * .057) + .71;
        float4 m = T3[a->fine].SampleLevel(S_REPEAT, u, 0);
        k += (m.r * .5 + m.a * .5 - .45) * .7 * near;
    }
    k = saturate((k - .20) * 1.7);
    k = lerp(k * n.a, 1 - k, saturate(h * 7));
    k = max(k, .34 * smoothstep(.30, .04, form));
    float r = saturate(remap(form, k * .80 * (1 - form * .45), 1) * (3 + 2 * near));
    if (near <= 0) return r;
    float3 u = float3(q.x, (y - f->time * 2) * 1.3, q.y) / (FINE_SIZE * .43) + .19;
    float2 m = T3[a->fine].SampleLevel(S_REPEAT, u, 0).ra;
    return r * lerp(1, .12 + 1.2 * smoothstep(.30, .72, m.x * .6 + m.y * .4 + (k - .5) * .25), near * .9);
}
float cloud_ext(Air* a, float2 q, float d, float h) {
    return d * CLOUD_EXT * layer(a, q).z * lerp(.45, 1.15, saturate(h * 2.5));
}

float bank_at(Frame* f, float3 p) {
    Air* a = f->air;
    float h = (p.y - a->bank_y) / a->bank_h;
    if (a->bank <= 0 || h > 1.5 || h < -4) return 0;
    float2 q = p.xz - f->origin.xz - a->drift * .55;
    float2 w = T2[a->plan].SampleLevel(S_REPEAT, q / 5200, 0).ra;
    float roof = .35 + .95 * w.y;
    float3 r = float3(q.x, p.y * 1.6 - f->time * .35, q.y);
    float n = vnoise(r / 46) * .55 + vnoise(r / 19 + 7) * .28 + vnoise(r / 7.3 + 3) * .17;
    return a->bank * smoothstep(roof, roof - .75, h + (n - .5) * .9) * smoothstep(.12, .62, n * .75 + w.x * .4);
}
