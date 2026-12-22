// Zeitliche Kantenglättung und Hochskalieren: aus kleiner Renderauflösung wird ein scharfes Vollbild.
#include "common.slang"
#include "view.slang"

struct Push {
    Frame* f;
    uint color, depth, motion, hist, out_;
};
[[vk::push_constant]] Push pc;

/// Tonwerte stauchen und zurück: Ein heller Punkt soll beim Mitteln nicht alles überstrahlen
float3 tm(float3 c) { return c / (1 + max(c.r, max(c.g, c.b))); }
float3 itm(float3 c) { return c / max(1 - max(c.r, max(c.g, c.b)), 1e-3); }
/// Helligkeit und zwei Farbdifferenzen, und zurück
float3 ycc(float3 c) {
    return float3(dot(c, float3(.25, .5, .25)), dot(c, float3(.5, 0, -.5)), dot(c, float3(-.25, .5, -.25)));
}
float3 rgb(float3 c) { return float3(c.x + c.y - c.z, c.x + c.z, c.x - c.y - c.z); }
/// Catmull-Rom mit fünf Zugriffen: Das alte Bild bleibt beim Verschieben scharf
float4 bicubic(Texture2D<float4> t, float2 uv, float2 size) {
    float2 p = uv * size, c = floor(p - .5) + .5, f = p - c;
    float2 w0 = f * (-.5 + f * (1 - .5 * f));
    float2 w1 = 1 + f * f * (-2.5 + 1.5 * f);
    float2 w2 = f * (.5 + f * (2 - 1.5 * f));
    float2 w3 = f * f * (-.5 + .5 * f);
    float2 w = w1 + w2;
    float2 o = w2 / w;
    float2 a = (c - 1) / size, b = (c + o) / size, d = (c + 2) / size;
    float4 r = t.SampleLevel(S_LINEAR, float2(b.x, a.y), 0) * w.x * w0.y
        + t.SampleLevel(S_LINEAR, float2(a.x, b.y), 0) * w0.x * w.y + t.SampleLevel(S_LINEAR, b, 0) * w.x * w.y
        + t.SampleLevel(S_LINEAR, float2(d.x, b.y), 0) * w3.x * w.y
        + t.SampleLevel(S_LINEAR, float2(b.x, d.y), 0) * w.x * w3.y;
    return r / (w.x * w0.y + w0.x * w.y + w.x * w.y + w3.x * w.y + w.x * w3.y);
}

[shader("compute")] [numthreads(8, 8, 1)]
void taa(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    if (any(float2(id.xy) >= f->out_res)) return;
    float2 uv = (float2(id.xy) + .5) / f->out_res;
    float2 sp = uv * f->res;
    float2 jc = sp - f->jitter * float2(1, 1);
    int2 c = int2(floor(sp + f->jitter));
    // Proben liegen durch den Jitter versetzt, Gewicht nach Abstand zum Zielpixel
    float3 sum = 0, m1 = 0, m2 = 0, lo = 1e9, hi = -1e9;
    float ws = 0, wn = 0, best = 0, bz = -1;
    int2 bp = c;
    float scale = f->out_res.x / f->res.x;
    for (int y = -1; y <= 1; y++)
        for (int x = -1; x <= 1; x++) {
            int2 q = clamp(c + int2(x, y), int2(0), int2(f->res) - 1);
            float3 s = ycc(tm(T2[pc.color].Load(int3(q, 0)).rgb));
            float2 d = (float2(q) + .5 - f->jitter) - sp;
            float r2 = dot(d, d) * scale * scale;
            float w = exp(-r2 * .85);
            sum += s * w;
            ws += w;
            best = max(best, w);
            float g = exp(-dot(d, d) * .9);
            m1 += s * g;
            m2 += s * s * g;
            wn += g;
            lo = min(lo, s);
            hi = max(hi, s);
            float z = T2[pc.depth].Load(int3(q, 0)).x;
            if (z > bz) {
                bz = z;
                bp = q;
            }
        }
    float3 cur = sum / max(ws, 1e-5);
    m1 /= wn;
    m2 /= wn;
    float3 sd = sqrt(max(m2 - m1 * m1, 0));
    float2 mv = T2[pc.motion].Load(int3(bp, 0)).xy;
    float2 pu = uv + mv;
    if (bz <= 0) {
        float4 q = mul(f->vp_prev, float4(ray_dir(f, uv) * 1000 + f->cam, 1));
        pu = q.xy / q.w * .5 + .5;
    }
    float4 h = 0;
    bool ok = f->reset != 1 && all(pu > 0) && all(pu < 1);
    if (ok) h = max(bicubic(T2[pc.hist], pu, f->out_res), 0);
    float3 hc = ycc(tm(h.rgb));
    float len = ok ? h.a : 0;
    float spd = length(mv * f->out_res);
    // Verlauf auf die Farbnachbarschaft begrenzen (Kegel statt harter Schnitt)
    float g = lerp(1.65, 1.0, saturate(spd / 12));
    float3 a = max(m1 - sd * g, lo), b = min(m1 + sd * g, hi);
    float3 cen = (a + b) * .5, ext = (b - a) * .5 + 1e-4;
    float3 v = hc - cen;
    float mx = max(abs(v.x / ext.x), max(abs(v.y / ext.y), abs(v.z / ext.z)));
    if (mx > 1) hc = cen + v / mx;
    float n = min(len, lerp(20, 10, saturate(spd / 30)));
    float al = ok ? saturate(best / (n * .55 + best)) : 1;
    al = max(al, mx > 1 ? .07 * best : 0);
    float3 r = itm(rgb(lerp(hc, cur, al)));
    RW[pc.out_][id.xy] = float4(select(isfinite(r), max(r, 0), float3(0)), min(n + best, 40));
}
