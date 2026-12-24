// Wolken im Bild: je Bild ein Sechzehntel der Strahlen, über die Zeit zu einem scharfen Bild zusammengesetzt.
// Dazu die Wolken ringsum für Spiegelungen und Umgebungslicht und die Karte ihrer Schatten.
#include "cloud_march.slang"
#include "view.slang"

struct Push {
    Frame* f;
    uint depth;
    uint dst, dst_info; // Ziel: Licht und Durchlass; Entfernung und Grenze in km
    uint src, src_info; // neue Strahlen
    uint hist, hist_info; // letztes Bild
    uint steps; // Schritte je Strahl; bei den anderen: 1 = es gibt noch keinen Verlauf
    uint2 size; // des Ziels
};
[[vk::push_constant]] Push pc;

static const int2 TURN[4] = { int2(0, 0), int2(1, 1), int2(1, 0), int2(0, 1) };
static const float OPEN = 1000; // km, wo nichts die Sicht begrenzt

/// Ferne der ersten festen Fläche in km
float limit_at(Frame* f, float2 uv, float3 d) {
    float z = T2[pc.depth].Load(int3(uv * f->res, 0)).x;
    return z <= 0 ? OPEN : f->near / z / max(dot(d, -f->view[2].xyz), .05) * 1e-3;
}
/// Licht und Durchlass. Ein Strahl ohne Ergebnis ist klare Luft, sonst bliebe er im Verlauf stehen
float4 sound(Seen s) {
    float4 v = float4(s.l, s.t);
    return all(isfinite(v)) ? v : float4(0, 0, 0, 1);
}
/// Ein Strahl je vier mal vier Bildpunkte des halben Bildes
[shader("compute")] [numthreads(8, 8, 1)]
void cloud_trace(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    if (any(id.xy >= pc.size)) return;
    float2 uv = (float2(id.xy * 2 + TURN[f->number & 3]) + .5) / float2(pc.size * 2);
    float3 d = ray_dir(f, uv);
    float lim = limit_at(f, uv, d);
    Seen s = { float3(0), 1, lim * 1000 };
    if (!before_clouds(f, lim * 1000)) s = look_up(f, d, lim * 1000, blue2(f, id.xy, 21).x, int(pc.steps));
    RW[pc.dst][id.xy] = sound(s);
    RW[pc.dst_info][id.xy] = float4(isfinite(s.far) ? min(s.far * 1e-3, OPEN) : OPEN, lim, 0, 0);
}

/// Gleiche Grenze der Sicht? Sonst gehört die Probe zum Berg nebenan
float same(float a, float b) { return exp(-abs(log2(max(a, .001) / max(b, .001))) * 4) + 1e-4; }

[shader("compute")] [numthreads(8, 8, 1)]
void cloud_join(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    if (any(id.xy >= pc.size)) return;
    int2 px = int2(id.xy), top = int2(pc.size / 2) - 1, q = min(px / 2, top);
    float2 uv = (float2(px) + .5) / float2(pc.size);
    float3 d = ray_dir(f, uv);
    float lim = limit_at(f, uv, d);
    if (before_clouds(f, lim * 1000)) {
        RW[pc.dst][id.xy] = float4(0, 0, 0, 1);
        RW[pc.dst_info][id.xy] = float4(min(lim, 80), lim, 0, 0);
        return;
    }
    bool mine = all(px == q * 2 + TURN[f->number & 3]);
    float4 sum = 0, lo = 1e9, hi = -1e9;
    float ws = 0, far = 0, fs = 0;
    float2 at = (float2(px) - float2(TURN[f->number & 3])) * .5;
    for (int y = -1; y <= 1; y++)
        for (int x = -1; x <= 1; x++) {
            int2 n = clamp(q + int2(x, y), int2(0), top);
            float4 c = T2[pc.src].Load(int3(n, 0));
            float2 i = T2[pc.src_info].Load(int3(n, 0)).xy, r = float2(n) - at;
            float g = same(i.y, lim), w = g * exp(-dot(r, r) * 1.6);
            sum += c * w;
            // Leere Luft hat keine Entfernung, sonst zöge sie den Rand einer nahen Wolke in die Ferne
            float v = w * (1.01 - c.a);
            far += min(i.x, 80) * v;
            fs += v;
            ws += w;
            if (g > .3) {
                lo = min(lo, c);
                hi = max(hi, c);
            }
        }
    float4 cur = sum / ws;
    far /= fs;
    if (mine) cur = T2[pc.src].Load(int3(q, 0));
    // Wohin die Wolke seit dem letzten Bild gewandert ist
    float3 p = f->cam + d * far * 1000 - float3(f->air->cloud_move.x, 0, f->air->cloud_move.y) * f->dt;
    float4 h = mul(f->vp_prev, float4(p, 1));
    float2 pu = h.xy / h.w * .5 + .5;
    float4 r = cur;
    if (f->reset != 1 && pc.steps == 0 && h.w > 0 && all(pu > 0) && all(pu < 1) && lo.x < 1e8) {
        float4 old = T2[pc.hist].SampleLevel(S_LINEAR, pu, 0);
        float2 oi = T2[pc.hist_info].SampleLevel(S_POINT, pu, 0).xy;
        float4 pad = (hi - lo) * .35 + .01 * abs(cur);
        old = clamp(old, lo - pad, hi + pad);
        float k = same(oi.y, lim) > .3 ? (mine ? .30 : .035) : 1;
        r = lerp(old, cur, k);
    }
    RW[pc.dst][id.xy] = select(isfinite(r), r, float4(0, 0, 0, 1));
    RW[pc.dst_info][id.xy] = float4(far, lim, 0, 0);
}

/// Ringsum, reihum ein Sechzehntel
[shader("compute")] [numthreads(8, 8, 1)]
void cloud_pano(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    if (any(id.xy >= pc.size)) return;
    uint turn = (id.x & 3) * 4 + (id.y & 3);
    if (f->reset != 1 && pc.steps == 0 && turn != (f->number * 7 & 15)) return;
    float a = ((id.x + .5) / pc.size.x - .5) * 2 * PI, e = (id.y + .5) / pc.size.y * PI;
    float3 d = float3(sin(e) * cos(a), cos(e), sin(e) * sin(a));
    Seen s = { float3(0), 1, 0 };
    // Von unten gesehen liegt unter dem Horizont keine Wolke
    if (d.y > -.02 || f->cam.y > f->air->cloud_low) s = look_up(f, d, 1e6, .5, 28);
    // Ferne Wolken versinken im Dunst
    float k = 1 - exp(-s.far / 38000);
    if ((f->air->on & AIR_SKY) != 0) s.l = lerp(s.l, sky_air(f, d) * (1 - s.t), k);
    RW[pc.dst][id.xy] = sound(s);
}

/// Schatten: durch die ganze Schicht in Richtung der Sonne
[shader("compute")] [numthreads(8, 8, 1)]
void cloud_shade_map(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    Air* a = f->air;
    if (any(id.xy >= pc.size)) return;
    if (f->reset != 1 && pc.steps == 0 && any(int2(id.xy & 1) != TURN[f->number & 3])) return;
    // Die Zelle der Welt, die gerade an diesem Platz liegt, siehe cloud_shade.slang
    const int m = SHADE_CELLS;
    float cell = a->shade_size / m;
    int2 mid = int2(round((a->shade_center - f->origin.xz) / cell)), k = int2(id.xy) - mid + m / 2;
    float2 u = (float2(mid + ((k % m) + m) % m - m / 2) + .5) * cell + f->origin.xz;
    float3 l = float3(f->sun_dir.x, max(f->sun_dir.y, .06), f->sun_dir.z);
    float3 p0 = float3(u.x, 0, u.y);
    float4 od = 0;
    const int n = 12;
    float dy = (a->cloud_high - a->cloud_low) / n;
    for (int i = 0; i < n; i++) {
        float y = a->cloud_low + (i + .5) * dy;
        float3 p = p0 + l * (y / l.y);
        float h, form = cloud_form(f, p, y, 1, h);
        // Was unterhalb liegt, wirft auf die höheren Stufen keinen Schatten, siehe cloud_shade
        float4 above = step(float4(0, 3, 6, 9), float(i));
        od += above * cloud_ext(a, p.xz - f->origin.xz, form * form, h) * dy / max(l.y, .25);
    }
    RW[pc.dst][id.xy] = exp(-od * .55);
}
