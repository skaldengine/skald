// Fertiges Bild einer 2D-Szene: Überstrahlen, Entwickeln, auf die Größe des Bildschirms bringen.
#include "flat_types.slang"

struct Look {
    float3 shadows;
    float exposure;
    float3 lights;
    float contrast, saturation, bloom, bloom_from, vignette, grain, fringe, heat, mosaic, scan, bend;
    float4 flash;
    float2 iris_at;
    float iris;
    uint shock_count;
    /// Ort ab der Bildmitte und Halbmesser in Metern, Stärke
    float4 shocks[4];
};
struct Push {
    Flat* f;
    Look* look;
    uint src, dst, aux, mode;
    float2 size, src_size;
    /// Bildschirmpunkte je gezeichnetem Punkt, Rest der Kamera in gezeichneten Punkten
    float scale;
    float2 rest;
    float fade, backdrop, amount;
};
[[vk::push_constant]] Push pc;

float3 take(float2 uv) { return T2[pc.src].SampleLevel(S_LINEAR, uv, 0).rgb; }

/// Verkleinern mit 13 Proben. Im ersten Schritt zählt nur, was heller ist als `bloom_from`
[shader("compute")] [numthreads(8, 8, 1)]
void down(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    float2 uv = (id.xy + .5) / pc.size, t = 1 / pc.src_size;
    float3 c = take(uv) * .125;
    static const float2 IN[4] = { float2(-1, -1), float2(1, -1), float2(-1, 1), float2(1, 1) };
    for (int i = 0; i < 4; i++) {
        c += take(uv + IN[i] * t) * .125;
        c += take(uv + IN[i] * t * 2) * .03125;
        c += take(uv + (i < 2 ? float2(i * 2 - 1, 0) : float2(0, i * 2 - 5)) * t * 2) * .0625;
    }
    if (pc.mode == 1) {
        c = min(c * pc.look->exposure, 40);
        float m = max(max(c.r, c.g), c.b), k = pc.look->bloom_from;
        float soft = saturate((m - k + .3) / .6);
        c *= max(m - k, soft * soft * .3) / max(m, 1e-4);
    }
    RW[pc.dst][id.xy] = float4(c, 1);
}
/// Vergrößern und zur nächsten Stufe geben
[shader("compute")] [numthreads(8, 8, 1)]
void up(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    float2 uv = (id.xy + .5) / pc.size, t = 1 / pc.src_size;
    float3 c = 0;
    for (int y = -1; y <= 1; y++)
        for (int x = -1; x <= 1; x++) c += take(uv + float2(x, y) * t) * (2 - abs(x)) * (2 - abs(y)) / 16;
    RW[pc.dst][id.xy] = float4(T2[pc.aux].SampleLevel(S_LINEAR, uv, 0).rgb + c * pc.amount, 1);
}

float3 coded(float3 c) { return select(c <= .0031308, c * 12.92, 1.055 * pow(max(c, 1e-6), 1 / 2.4) - .055); }

/// Stelle im gezeichneten Bild so, dass Punkte Quadrate bleiben und nur an ihren Kanten ineinander übergehen
float2 crisp(float2 p) {
    float2 i = floor(p), f = p - i;
    return i + clamp(f * pc.scale, 0, .5) + clamp((f - 1) * pc.scale + .5, 0, .5);
}
float3 picture(float2 px) {
    float2 p = pc.src_size * .5 + (px - pc.size * .5) / pc.scale + pc.rest;
    if (pc.f->pixel) p = crisp(p);
    float2 uv = p / pc.src_size;
    float3 c = take(uv);
    if (pc.backdrop > 0) {
        // Hinter einem Menü: Mattglas aus zwei Ringen
        float3 b = 0;
        for (int i = 0; i < 24; i++) {
            float a = i * 2.399963, r = sqrt((i + .5) / 24) * pc.size.y * .022 / pc.scale;
            b += take(uv + float2(cos(a), sin(a)) * r / pc.src_size);
        }
        c = lerp(c, b / 24 * .55, pc.backdrop);
    }
    return c;
}
/// Woher das Bild für diese Stelle kommt: gewölbtes Glas, Kästchen, Druckwellen, Hitze. `out`: hinter dem Rand
float2 bent(float2 px, out bool outside) {
    Look* l = pc.look;
    outside = false;
    float metre = pc.f->texels * pc.scale;
    if (l->bend > 0) {
        float2 q = px / pc.size * 2 - 1;
        q *= 1 + dot(q.yx, q.yx) * .09 * l->bend;
        outside = any(abs(q) > 1);
        px = (q * .5 + .5) * pc.size;
    }
    if (l->mosaic > 1) {
        float k = l->mosaic * pc.size.y / 1080;
        px = (floor(px / k) + .5) * k;
    }
    for (uint i = 0; i < min(l->shock_count, 4); i++) {
        float4 s = l->shocks[i];
        float2 d = px - (pc.size * .5 + s.xy * float2(1, -1) * metre);
        float far = length(d), x = (far / metre - s.z) / .55;
        if (abs(x) < 3) px -= d / max(far, 1e-3) * exp(-x * x) * s.w * .5 * metre;
    }
    if (l->heat > 0) {
        float2 p = px / metre;
        float t = pc.f->time;
        float x = value2(p * float2(1.5, 3) + float2(0, t * 2.6)), y = value2(p * float2(2, 3.5) + float2(9, t * 3.1));
        px += (float2(x, y) - .5) * l->heat * .12 * metre;
    }
    return px;
}
/// Bis 0.75 bleibt jede Farbe, wie sie gemalt ist, darüber läuft sie weich gegen Weiß
float3 shoulder(float3 c) {
    float m = max(max(c.r, c.g), max(c.b, 1e-4));
    if (m <= .75) return c;
    float to = .75 + .25 * (1 - exp(-(m - .75) * 2.4));
    return lerp(c * to / m, to, saturate((m - 1.2) * .11));
}

[shader("compute")] [numthreads(8, 8, 1)]
void finish(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    Look* l = pc.look;
    float2 at0 = id.xy + .5, q = at0 / pc.size - .5;
    bool outside;
    float2 px = bent(at0, outside);
    float3 c = picture(px);
    if (l->fringe > 0) {
        float2 d = q * dot(q, q) * l->fringe * pc.size.y * .02;
        c.r = picture(px + d).r;
        c.b = picture(px - d).b;
    }
    c *= l->exposure;
    float2 at = (pc.src_size * .5 + (px - pc.size * .5) / pc.scale + pc.rest) / pc.src_size;
    if (pc.f->lit && pc.f->air > 0) {
        float3 a = T2[pc.f->l0].SampleLevel(S_LINEAR, at, 0).rgb;
        float w = T2[pc.f->l0].SampleLevel(S_LINEAR, at, 0).a;
        c += a / max(lum(a), 1e-4) * w * pc.f->air * l->exposure;
    }
    c += T2[pc.aux].SampleLevel(S_LINEAR, at, 0).rgb * l->bloom * .35;
    float v = lum(c), k = smoothstep(0, .6, v);
    c *= lerp(l->shadows, l->lights, k);
    c = max(lerp(lum(c), c, l->saturation), 0);
    if (l->contrast != 1) c = .18 * pow(c / .18, l->contrast);
    c *= 1 - l->vignette * smoothstep(.1, .75, dot(q, q) * 1.6);
    c = lerp(c, l->flash.rgb, saturate(l->flash.a));
    c = coded(shoulder(c)) * pc.fade;
    if (l->scan > 0) {
        // Zeilen eines alten Fernsehers: im Pixelstil eine je Punkt, sonst 270
        float row = pc.f->pixel ? pc.scale : pc.size.y / 270;
        c *= 1 - l->scan * .55 * smoothstep(.25, .5, abs(frac(px.y / row) - .5));
    }
    if (l->iris > 0) {
        float metre = pc.f->texels * pc.scale;
        float2 m = pc.size * .5 + l->iris_at * float2(1, -1) * metre;
        float2 far = max(m, pc.size - m);
        float r = length(far) * (1 - l->iris) - 1;
        c *= saturate(r - length(px - m) + .5);
    }
    if (outside) c = 0;
    float n = hash12(at0 + frac(pc.f->time) * 61) - .5;
    c += n * (l->grain * .06 + 1 / 255.0);
    RW[pc.dst][id.xy] = float4(saturate(c), 1);
}
