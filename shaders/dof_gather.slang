// Unschärfe: Jeder Punkt sammelt ein, was seine Nachbarn über ihn streuen. Vorn und hinten sind getrennte Ebenen,
// damit Unscharfes vorn über Scharfes reicht, aber nie umgekehrt (nach Jimenez 2014 und Abadie 2018).
#pragma once
#include "dof_types.slang"

/// Ringe mit je 8 Proben mehr. Stufe des Bildes so, dass sich die Proben berühren
void gather(float2 uv, float R, bool near_, out float4 res) {
    Develop* d = pc.d;
    float2 high = 1 / pc.size.y * float2(pc.size.y / pc.size.x, 1);
    int rings = R < 3 ? 2 : R < 9 ? 3 : 4;
    float gap = R / (rings + .5), level = max(log2(gap * .75), 0);
    float each = gap * gap * .25; // Fläche je Probe durch π
    float3 sum = 0;
    float cover = 0, all = 0;
    for (int r = 0; r <= rings; r++) {
        int n = max(r * 8, 1);
        for (int i = 0; i < n; i++) {
            float2 o = rim(d, (i + .5 * (r & 1)) * 2 * PI / n) * r;
            float2 u = uv + o * gap * high;
            float4 s = T2[pc.src].SampleLevel(S_LINEAR, u, level);
            float c = near_ ? -s.a : s.a, far = r * gap;
            // Reicht sein Kreis bis hierher? Weicher Rand von einem Probenabstand
            float soft = max(gap * .5, .5);
            float k = saturate((c - far) / soft + .5) * step(.25, c);
            if (k <= 0) continue;
            float size = max(c, gap * .5 + .25);
            k *= passes(d, o * gap / size, u) / (size * size);
            sum += s.rgb * k;
            all += k;
            cover += k * each;
        }
    }
    res = float4(sum / max(all, 1e-6), saturate(cover * 1.15));
    if (all <= 0) res = float4(T2[pc.src].SampleLevel(S_LINEAR, uv, 0).rgb, 0);
}

/// src: halbes Bild mit Kreis und Stufen, aux: Kacheln. dst: hinten, dst2: vorn mit Deckung
[shader("compute")] [numthreads(8, 8, 1)]
void dof_gather(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    float2 uv = (float2(id.xy) + .5) / pc.size;
    float2 m = T2[pc.aux].SampleLevel(S_POINT, (float2(id.xy) + .5) / TILE / pc.src_size, 0).xy;
    float4 back = float4(T2[pc.src].SampleLevel(S_POINT, uv, 0).rgb, 0), front = 0;
    if (m.y > .4) gather(uv, m.y, false, back);
    if (m.x > .4) gather(uv, m.x, true, front);
    RW[pc.dst][id.xy] = back;
    RW[pc.dst2][id.xy] = front;
}
/// Lücken zwischen den Proben schließen: Mittel der neun Nachbarn, hell zählt nach seiner Deckung
[shader("compute")] [numthreads(8, 8, 1)]
void dof_smooth(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    float2 uv = (float2(id.xy) + .5) / pc.size;
    float4 a = 0, b = 0;
    float w = 0;
    for (int y = -1; y <= 1; y++)
        for (int x = -1; x <= 1; x++) {
            float k = (2 - abs(x)) * (2 - abs(y));
            float2 u = uv + float2(x, y) / pc.size;
            a += T2[pc.src].SampleLevel(S_POINT, u, 0) * k;
            float4 s = T2[pc.aux].SampleLevel(S_POINT, u, 0);
            b += float4(s.rgb * s.a, s.a) * k;
            w += k;
        }
    RW[pc.dst][id.xy] = a / w;
    RW[pc.dst2][id.xy] = b / w; // Farbe mal Deckung
}
/// Zusammensetzen in voller Auflösung: scharf, dahinter weich, davor weich. aux: hinten, extra: vorn
[shader("compute")] [numthreads(8, 8, 1)]
void dof_merge(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    float2 uv = (float2(id.xy) + .5) / pc.size;
    float3 c = T2[pc.src].Load(int3(id.xy, 0)).rgb;
    float r = circle(T2[pc.depth].SampleLevel(S_POINT, uv, 0).x, pc.size.y);
    float4 back = T2[pc.aux].SampleLevel(S_LINEAR, uv, 0);
    c = lerp(c, back.rgb, smoothstep(.6, 2.2, r));
    float4 front = T2[pc.extra].SampleLevel(S_LINEAR, uv, 0);
    // Wer selbst vorn unscharf ist, zeigt nie sein scharfes Bild
    float own = smoothstep(.6, 2.2, -r) * step(.02, front.a);
    float k = max(front.a, own);
    c = lerp(c, front.rgb / max(front.a, 1e-4), k);
    RW[pc.dst][id.xy] = float4(c, 1);
}
