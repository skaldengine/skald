// Nachbearbeitung: Belichtung, Lichthof, Tiefenschärfe, Tonkurve, Schärfe, Korn.
#include "common.slang"
struct Push { Frame* f; uint src, dst, aux, depth; float2 size; float2 src_size; float amount; uint mode; float* expo; };
[[vk::push_constant]] Push pc;

[shader("compute")] [numthreads(8, 8, 1)]
void down(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return; float2 uv = (float2(id.xy) + .5) / pc.size, t = 1 / pc.src_size; Texture2D<float4> s = T2[pc.src]; float3 c = 0; float w = 0;
    static const float2 o[13] = { float2(0, 0), float2(-1, -1), float2(1, -1), float2(-1, 1), float2(1, 1), float2(-2, 0), float2(2, 0), float2(0, -2), float2(0, 2), float2(-2, -2), float2(2, -2), float2(-2, 2), float2(2, 2) };
    static const float k[13] = { .125, .125, .125, .125, .125, .0625, .0625, .0625, .0625, .03125, .03125, .03125, .03125 };
    for (int i = 0; i < 13; i++) { float3 q = s.SampleLevel(S_LINEAR, uv + o[i] * t, 0).rgb; float g = k[i]; if (pc.mode == 1) { q = min(q, 60 / pc.f->exposure); g /= 1 + lum(q) * pc.f->exposure * .25; } c += q * g; w += g; }
    RW[pc.dst][id.xy] = float4(c / w, 1);
}
[shader("compute")] [numthreads(8, 8, 1)]
void up(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return; float2 uv = (float2(id.xy) + .5) / pc.size, t = 1 / pc.src_size; Texture2D<float4> s = T2[pc.src]; float3 c = s.SampleLevel(S_LINEAR, uv, 0).rgb * 4;
    for (int i = 0; i < 4; i++) { float2 o = float2((i & 1) * 2 - 1, (i >> 1) * 2 - 1); c += s.SampleLevel(S_LINEAR, uv + o * t, 0).rgb + 2 * s.SampleLevel(S_LINEAR, uv + (i < 2 ? float2(o.x, 0) : float2(0, o.x)) * t, 0).rgb; }
    RW[pc.dst][id.xy] = float4(lerp(T2[pc.aux].Load(int3(id.xy, 0)).rgb, c / 16, pc.amount), 1);
}
/// Mittlere Helligkeit, Bildmitte zählt mehr, langsame Anpassung wie beim Auge
[shader("compute")] [numthreads(1, 1, 1)]
void meter(uint3 id: SV_DispatchThreadID) {
    float s = 0, w = 0; for (int y = 0; y < 16; y++) for (int x = 0; x < 24; x++) { float2 u = (float2(x, y) + .5) / float2(24, 16); float k = exp(-dot(u - .5, u - .5) * 3); s += k * log2(lum(T2[pc.src].SampleLevel(S_LINEAR, u, 0).rgb) + 1e-4); w += k; }
    float t = clamp(.16 / exp2(s / w), .55, 2.4); t = pow(t, .55); float o = pc.expo[0]; pc.expo[0] = o <= 0 || pc.f->reset == 1 ? t : lerp(o, t, 1 - exp(-pc.f->dt * 1.6));
}
/// Tiefenschärfe mit Kreisblende, für Zwischensequenzen und Bosskamera
[shader("compute")] [numthreads(8, 8, 1)]
void dof(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return; Frame* f = pc.f; float2 uv = (float2(id.xy) + .5) / pc.size;
    #define COC(u) (clamp((1 - f->focus * T2[pc.depth].SampleLevel(S_POINT, u, 0).x / f->near) * f->aperture, -1, 1) * pc.size.y * .018)
    float c0 = COC(uv); float3 c = T2[pc.src].SampleLevel(S_LINEAR, uv, 0).rgb; float w = 1; float R = pc.size.y * .018 * min(f->aperture, 1.0); float j = blue2(f, id.xy, 7).x * 6.28;
    for (int i = 1; i < 44; i++) { float r = sqrt(float(i) / 44) * R, a = i * 2.39996 + j; float2 u = uv + float2(cos(a), sin(a)) * r / pc.size; float cc = COC(u); float k = saturate(abs(cc) - r + 1.5); if (cc > c0 + 1) k *= saturate(abs(c0) * .5); float3 q = T2[pc.src].SampleLevel(S_LINEAR, u, 0).rgb; k *= 1 + lum(q) * f->exposure * .12; c += q * k; w += k; }
    RW[pc.dst][id.xy] = float4(c / w, 1);
}

float3 agx(float3 c) {
    // AgX (Troy Sobotka), Näherung von Benjamin Wrensch, mit kräftigerem Look
    c = float3(dot(c, float3(.842479062253094, .0784335999999992, .0792237451477643)), dot(c, float3(.0423282422610123, .878468636469772, .0791661274605434)), dot(c, float3(.0423756549057051, .0784336, .879142973793104)));
    c = saturate((log2(max(c, 1e-10)) + 12.47393) / 16.5); float3 x2 = c * c, x4 = x2 * x2; c = 15.5 * x4 * x2 - 40.14 * x4 * c + 31.96 * x4 - 6.868 * x2 * c + .4298 * x2 + .1191 * c - .00232;
    c = pow(max(c, 0), 1.16); float l = lum(c); c = l + (c - l) * 1.22;
    return max(float3(dot(c, float3(1.19687900512017, -.0980208811401368, -.0990297440797205)), dot(c, float3(-.0528968517574562, 1.15190312990417, -.0989611768448433)), dot(c, float3(-.0529716355144438, -.0980434501171241, 1.15107367264116))), 0);
}
[shader("compute")] [numthreads(8, 8, 1)]
void final(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return; Frame* f = pc.f; int2 px = int2(id.xy); float2 uv = (float2(px) + .5) / pc.size; float ex = f->exposure * pc.expo[0];
    if (f->debug > 0) { RW[pc.dst][id.xy] = float4(sqrt(saturate(T2[pc.src].Load(int3(px, 0)).rgb)), 1); return; }
    // Schärfen ohne Säume: Stärke richtet sich nach dem örtlichen Kontrast
    float3 c = T2[pc.src].Load(int3(px, 0)).rgb; float3 n = 0; float lo = 1e9, hi = 0; for (int i = 0; i < 4; i++) { int2 o = i == 0 ? int2(1, 0) : i == 1 ? int2(-1, 0) : i == 2 ? int2(0, 1) : int2(0, -1); float3 q = T2[pc.src].Load(int3(clamp(px + o, int2(0), int2(pc.size) - 1), 0)).rgb; n += q; float l = lum(q); lo = min(lo, l); hi = max(hi, l); }
    float l0 = lum(c); lo = min(lo, l0); hi = max(hi, l0); float k = pc.amount * saturate(min(lo, 1.5 / ex - min(hi, 1.5 / ex)) / max(hi, 1e-5) + .25); c = max(c * (1 + k) - n * k * .25, 0);
    c = lerp(c, T2[pc.aux].SampleLevel(S_LINEAR, uv, 0).rgb, .075) * ex;
    float2 q = uv - .5; q.x *= pc.size.x / pc.size.y * .75; c *= 1 - f->vignette * smoothstep(.15, 1.0, dot(q, q) * 2.2);
    c = agx(c); if (f->contrast != 1) c = min(pow(max(c / .42, 1e-5), f->contrast) * .42, lerp(c, 1, .35)); float l = lum(c); c = l + (c - l) * f->saturation; c = c + f->grade_lift * (1 - c) * (1 - c) * .5;
    float g = (blue2(f, id.xy, 8).x - .5); c += g * lerp(.022, .006, saturate(l)); c = saturate(c) * f->fade;
    RW[pc.dst][id.xy] = float4(pow(c, 1.0) , 1);
}
