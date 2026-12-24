// Wo Haare aus `groom` wachsen, wenn das Material Kugeln nennt. Gegenstück: `GroomDesc::balls` in
// crates/skald-render/src/res/groom/spots.rs
#pragma once

/// 0 = kahl, 1 = ganz lang. spots: Mitte im Modell und Radius. soft: weicher Rand in Metern, 0 = keine Kugel mehr,
/// negativ = hier wächst nichts
float spots_at(float4 spots[4], float4 soft, float3 p) {
    if (soft.x == 0) return 1;
    float on = 0;
    [unroll]
    for (int k = 0; k < 4; k++) {
        if (soft[k] == 0) continue;
        float in_ = smoothstep(0, 1, saturate((spots[k].w - length(p - spots[k].xyz)) / abs(soft[k])));
        on = soft[k] > 0 ? max(on, in_) : on * (1 - in_);
    }
    return on;
}
