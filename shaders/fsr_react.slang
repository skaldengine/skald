// FSR 3.1: Was darf der Verlauf je Bildpunkt noch sagen? Aufgedecktes, neues Licht, Durchscheinendes, dünne Linien.
// Copyright (C) 2024 Advanced Micro Devices, Inc. MIT License, siehe fsr_types.slang
#pragma once
#include "fsr_types.slang"

#define DEPTH T2[pc.src[0]]
#define MOTION T2[pc.src[1]]
#define MASK T2[pc.src[2]]
#define CHANGE T2[pc.src[3]]
#define KEPT T2[pc.src[4]]
#define LUMA T2[pc.src[5]]

/// Kachel und ihr Rand, einmal für alle gelesen: Durchscheinendes und Helligkeit
groupshared float2 DOTS[RIM * RIM];
float2 dot_at(int2 q) {
    int3 p = int3(clamp_px(q, int2(render())), 0);
    return float2(MASK.Load(p).x, LUMA.Load(p).x);
}

/// 1 = hier stand im letzten Bild etwas davor
float uncovered(float2 uv, float2 mv, float d) {
    Four b = four(uv + steady(mv, d), render());
    float sum = 0, ws = 0;
    for (int k = 0; k < 4; k++) {
        int2 q = clamp_px(b.base + CORNER[k], int2(render()));
        if (b.w[k] <= SPLAT_MIN) continue;
        float old = meters(asfloat(pc.recon[q.y * int(render().x) + q.x])), diff = d - old;
        if (diff <= FP32_MIN) return 0;
        float need = 1.37e-5 * length(render() * .5) * max(d, old);
        sum += saturate(need / diff) * b.w[k];
        ws += b.w[k];
    }
    return ws > 0 ? saturate(1 - sum / ws) : 0;
}
/// Bewegt sich, was dort lag, anders als dieser Punkt?
float diverging(float2 uv, float2 mv, float z) {
    int2 q = clamp_px(int2((uv + mv) * render()), int2(render()));
    float own = speed4k(mv), other = speed4k(MOTION.Load(int3(q, 0)).xy);
    if (own <= 0) return 0;
    return (1 - saturate(other / own)) * ratio(meters(DEPTH.Load(int3(q, 0)).x), meters(z), 0) * saturate(own / 10);
}
/// Dünne Linie: hebt sich von den Nachbarn ab und ist nirgends zwei Punkte breit
float thin(int2 px, int2 own, bool pooled) {
    static const int2 O[9] = { int2(0, 0), int2(-1, -1), int2(0, -1), int2(1, -1), int2(-1, 0), int2(1, 0), int2(-1, 1),
        int2(0, 1), int2(1, 1) };
    float v[9], lo = 1e30, hi = FP32_MIN, e = exposure();
    for (int k = 0; k < 9; k++) {
        if (pooled) v[k] = DOTS[rim_at(own + O[k])].y * e;
        else v[k] = LUMA.Load(int3(clamp_px(px + O[k], int2(render())), 0)).x * e;
        lo = min(lo, v[k]);
        hi = max(hi, v[k]);
    }
    float olo = 1e30, ohi = 0;
    uint like = 1;
    for (int k = 1; k < 9; k++) {
        if (abs(v[k] - v[0]) / max(hi - lo, 1e-9) < .9) like |= 1u << k;
        else {
            olo = min(olo, v[k]);
            ohi = max(ohi, v[k]);
        }
    }
    if (!(v[0] > ohi || v[0] < olo)) return 0;
    static const uint WIDE[4] = { 0x17, 0x2d, 0xd1, 0x1a1 };
    for (int k = 0; k < 4; k++)
        if ((like & WIDE[k]) == WIDE[k]) return 0;
    return 1 - lo / hi;
}

/// Ausgaben: Masken (Mischstärke, aufgedeckt, neues Licht, Vertrauen), Vertrauen für das nächste Bild, neue Linien
[shader("compute")] [numthreads(8, 8, 1)]
void fsr_react(uint3 id: SV_DispatchThreadID, uint3 tile: SV_GroupID, uint3 own: SV_GroupThreadID,
    uint index: SV_GroupIndex) {
    int2 px = int2(id.xy), size = int2(render());
    bool pooled = saves(pc.f, T_UPSCALE_GROUP);
    if (pooled)
        for (uint k = index; k < RIM * RIM; k += 64) DOTS[k] = dot_at(rim_px(tile.xy, k));
    GroupMemoryBarrierWithGroupSync();
    if (any(px >= size)) return;
    float2 uv = (float2(px) + .5) / render(), mv = MOTION.Load(int3(px, 0)).xy;
    float z = DEPTH.Load(int3(px, 0)).x;
    float open = uncovered(uv, mv, meters(z));
    float reactive = 0;
    for (int y = -1; y <= 1; y++)
        for (int x = -1; x <= 1; x++) {
            if (pooled) reactive = max(reactive, DOTS[rim_at(int2(own.xy) + int2(x, y))].x);
            else reactive = max(reactive, MASK.Load(int3(clamp_px(px + int2(x, y), size), 0)).x);
        }
    float change = max(reactive, saturate(CHANGE.SampleLevel(S_LINEAR, uv - jit() / render(), 0).x));
    float mix = max(diverging(uv, mv, z), MASK.SampleLevel(S_LINEAR, uv, 0).y);
    float kept = inside(uv + mv) && pc.i->first == 0 ? KEPT.SampleLevel(S_LINEAR, uv + mv, 0).x : 0;
    kept = lerp(kept, 0, change);
    kept = lerp(kept, min(-1 / 3.0, kept), open);
    if (round(kept * 100) <= 1) kept = 0;
    RW[pc.dst[1]][px] = saturate(kept + 1 / 3.0);
    RW[pc.dst[0]][px] = saturate(float4(mix, open, change, kept));
    float line_ = thin(px, int2(own.xy), pooled);
    int2 o = to_output(px);
    if (line_ > .01 && on_screen(o, int2(output()))) RW[pc.dst[2]][o] = line_;
}
