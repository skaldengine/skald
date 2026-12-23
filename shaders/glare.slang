// Licht, das im Objektiv streut: Staub auf der Linse, Spiegelbilder zwischen den Linsen, anamorphe Streifen.
#pragma once
#include "develop_types.slang"
#include "math.slang"
#include "noise.slang"

/// Nur was heller ist als weißes Papier, in belichteten Werten
float3 bright(uint img, float2 uv, float from) {
    if (any(uv <= 0) || any(uv >= 1)) return 0;
    float3 c = T2[img].SampleLevel(S_LINEAR, uv, 0).rgb * pc.f->exposure * pc.expo[0];
    float l = lum(c);
    return c * (max(l - from, 0) / max(l, 1e-4)) * min(1, 40 / max(l, 1e-4));
}
/// Spiegelbilder und Streifen in einem kleinen Bild. src: mittlere Stufe des Lichthofs, aux: gröbere
[shader("compute")] [numthreads(8, 8, 1)]
void glare(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    Develop* d = pc.d;
    float2 uv = (float2(id.xy) + .5) / pc.size, m = .5 - uv;
    float aspect = pc.size.x / pc.size.y;
    float3 c = 0;
    if (d->flares > 0) {
        // Jede Linsenfläche wirft ihr eigenes, verschieden großes Bild auf die andere Seite der Mitte
        static const float k[5] = { -1.65, -.72, .38, .92, 2.3 };
        static const float3 t[5] = { float3(.35, .6, 1), float3(1, .75, .4), float3(.4, 1, .75), float3(.7, .5, 1),
            float3(1, .55, .35) };
        for (int i = 0; i < 5; i++) {
            float2 q = .5 + m * k[i];
            // Zerlegt in Farben, zum Rand hin stärker
            float2 s = m * k[i] * .025;
            uint img = i & 1 ? pc.src : pc.aux;
            float3 g = float3(bright(img, q - s, 3).r, bright(img, q, 3).g, bright(img, q + s, 3).b);
            c += g * t[i] * smoothstep(.75, .15, length((q - .5) * float2(aspect, 1)));
        }
        // Lichtkranz in festem Abstand zur Mitte
        float2 n = normalize(m * float2(aspect, 1) + 1e-5) / float2(aspect, 1) * .42;
        float r = length(m * float2(aspect, 1));
        float3 h = float3(bright(pc.aux, uv + n * .97, 4).r, bright(pc.aux, uv + n, 4).g,
            bright(pc.aux, uv + n * 1.03, 4).b);
        c = (c * .012 + h * .02 * smoothstep(.1, .42, r) * smoothstep(.95, .5, r)) * d->flares;
    }
    if (d->streak > 0) {
        float3 s = 0;
        float w = 0;
        for (int i = -24; i <= 24; i++) {
            float x = sign(i) * i * i / 576.0 * .5, k = exp(-abs(x) * 7) * (1 + abs(i)) / 25;
            s += bright(pc.src, uv + float2(x, 0), 2.5) * k;
            w += k;
        }
        c += s / w * d->streak * .35 * d->streak_color.rgb;
    }
    RW[pc.dst][id.xy] = float4(c, 1);
}

/// Staub und Schlieren, einmal gemalt: Flecken außer der Schärfe, Kratzer, Fingerabdrücke
[shader("compute")] [numthreads(8, 8, 1)]
void dirt(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    float2 p = (float2(id.xy) + .5) / pc.size.y;
    float v = 0;
    for (int k = 0; k < 3; k++) {
        float n = k == 0 ? 5 : k == 1 ? 13 : 34;
        float2 c = floor(p * n);
        for (int y = -1; y <= 1; y++)
            for (int x = -1; x <= 1; x++) {
                float3 q = float3(c + float2(x, y), k * 17 + 3);
                float a = hash31(q);
                if (a > .42) continue;
                float2 o = p * n - (q.xy + float2(hash31(q + 5.3), hash31(q + 9.1)));
                float r = lerp(.12, .62, hash31(q + 2.7)), s = length(o);
                // Scheibe mit hellerem Rand, wie Staub außerhalb der Schärfe
                float disc = smoothstep(r, r * .86, s) * (.45 + .55 * smoothstep(r * .4, r * .95, s));
                v += disc * hash31(q + 1.9) * (k == 0 ? .16 : k == 1 ? .22 : .30);
            }
    }
    float smear = smoothstep(.42, .75, fbm3(float3(p * float2(2.2, 7) + 3, 1.7), 5));
    float film = fbm3(float3(p * 3.1, 8.2), 4);
    RW[pc.dst][id.xy] = saturate(v * (.4 + film) + smear * .22 + film * .10);
}
