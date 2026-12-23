// Bogen mit Rauchballen: Jeder entsteht einmal als kleines Volumen und wird aus sechs Richtungen beleuchtet. Beim
// Zeichnen genügen dann zwei Bilder, um ihn unter jedem Licht wie ein Volumen aussehen zu lassen.
#include "math.slang"
#include "noise.slang"

struct Push {
    Frame* f;
    uint vol_out, vol, sheet_a, sheet_b;
    uint kind, phase; // welcher Ballen, wie weit er sich schon auflöst (0 bis 7)
};
[[vk::push_constant]] Push pc;
static const int N = 64, TILE = 128;

float billow(float3 p, int o) {
    float s = 0, a = .5;
    for (int i = 0; i < o; i++) {
        s += a * abs(vnoise(p) * 2 - 1);
        p = p * 2.07 + float3(17.1, 3.7, 9.2);
        a *= .5;
    }
    return s;
}
[shader("compute")] [numthreads(4, 4, 4)]
void puff_shape(uint3 id: SV_DispatchThreadID) {
    float3 p = (float3(id) + .5) / N * 2 - 1;
    float t = pc.phase / 7.0;
    float3 seed = float3(pc.kind * 7.31, pc.kind * 3.77, pc.kind * 5.93);
    // Verzerren, damit keine Kugeln übrig bleiben
    float3 w = float3(vnoise(p * 1.6 + seed), vnoise(p * 1.6 + seed + 21), vnoise(p * 1.6 + seed + 43)) - .5;
    float3 q = p + w * .55;
    float d = 0;
    for (uint k = 0; k < 6; k++) {
        uint s = pcg(pc.kind * 97 + k * 13 + 5);
        float3 c = (float3(rnd(s), rnd(s), rnd(s)) - .5) * .80;
        float r = lerp(.28, .50, rnd(s)) * (1 + t * .15);
        d += sq(saturate(1 - dot(q - c, q - c) / (r * r)));
    }
    // Zum Rand hin dünner: Was dort steht, zerfressen die Fransen, eine Kugel ist nie zu sehen
    d = (1 - exp(-d * 2.2)) * smoothstep(1, .30, length(p));
    float b = billow(p * (2.3 - t * .5) + seed * 1.7, 5), n = fbm3(p * 4.5 + seed, 4);
    float v = d * 1.45 - b * lerp(.75, 1.35, t) - (n - .5) * lerp(.3, .8, t) - t * .12;
    v = saturate(v * lerp(1.9, 1.1, t));
    RW3[pc.vol_out][id] = float4(v, 0, 0, 0);
}
float thick(float3 p) { return T3[pc.vol].SampleLevel(S_LINEAR, p * .5 + .5, 0).x; }
/// Anteil Licht, der aus Richtung d bis p durchkommt
float through(float3 p, float3 d) {
    float s = 0;
    for (int i = 0; i < 9; i++) {
        float3 q = p + d * (i + .6) * .13;
        if (any(abs(q) > 1)) break;
        s += thick(q);
    }
    // Mehrfach gestreutes Licht dringt tiefer ein, als das Gesetz allein erlaubt
    return exp(-s * .13 * 5.2) * .75 + exp(-s * .13 * 1.3) * .25;
}
/// a: rechts, links, oben, Deckkraft. b: unten, vorn, hinten, Deckkraft
[shader("compute")] [numthreads(8, 8, 1)]
void puff_light(uint3 id: SV_DispatchThreadID) {
    float2 uv = (float2(id.xy) + .5) / TILE * 2 - 1;
    float3 a = 0, b = 0;
    float tr = 1, st = 2.0 / 40;
    for (int i = 0; i < 40; i++) {
        float3 p = float3(uv, 1 - (i + .5) * st);
        float v = thick(p);
        if (v < .003) continue;
        float cut = exp(-v * st * 4.2), w = tr * (1 - cut);
        a += w * float3(through(p, float3(1, 0, 0)), through(p, float3(-1, 0, 0)), through(p, float3(0, 1, 0)));
        b += w * float3(through(p, float3(0, -1, 0)), through(p, float3(0, 0, 1)), through(p, float3(0, 0, -1)));
        tr *= cut;
    }
    float o = 1 - tr;
    uint2 at = uint2(pc.phase, pc.kind) * TILE + id.xy;
    // Mit der Deckkraft malgenommen: So stimmen auch die verkleinerten Stufen
    RW[pc.sheet_a][at] = float4(a, o);
    RW[pc.sheet_b][at] = float4(b, o);
}
