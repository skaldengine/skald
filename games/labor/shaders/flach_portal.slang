// Ein Strudel in einem Tor: was dahinter liegt, wird eingesogen. values: Tempo, Stärke des Leuchtens.
#include "flat_effect.slang"

void effect(inout Point p) {
    // Ganze Punkte, damit es zum Pixelstil passt
    float2 q = (floor(p.uv * p.size) + .5) / p.size;
    float2 d = (q - float2(.5, .55)) * float2(1, p.size.y / p.size.x);
    float r = length(d), a = atan2(d.y, d.x), t = p.time * p.values.x;
    float arms = sin(a * 3 + 7 / (r + .25) - t * 2.2) * .5 + .5;
    float n = value2(d * 7 + float2(0, -t)) * .6 + value2(d * 15 - t * .7) * .4;
    float k = floor(saturate(arms * .7 + n * .6 - r * .35) * 5) / 5;
    float3 behind = p.behind(-d * .05 * (1.2 - r));
    float3 c = lerp(float3(.02, .05, .16), float3(.10, .75, 1.0), k * k);
    float a0 = p.color.a;
    p.color = float4(lerp(behind * .5, c, .45 + k * .5) * a0, a0);
    p.glow = c * k * p.values.y;
}
