// Schatten der Haare aufeinander und auf Haut und Kleidung daneben. Die Strahlen kennen nur die Haut: Was die Haare
// darüber schlucken, steht in einem kleinen Bild von der Sonne aus (hair_draw.slang) und kommt hier hinzu.
#include "face.slang"
#include "hair_types.slang"
#include "view.slang"

/// Kante des Schattenbildes und einer Kachel. Gegenstück: crates/skald-render/src/frame/hair/shade.rs
static const float MAP = 1024, TILE = 512;

/// Anteil des Lichts, der durch die Haare einer Fläche bis hierher kommt. glow: So viel reichen sie weiter
float through(Hair* h, float3 p, float glow) {
    float3 x, y, d = p - h->mid;
    basis(pc.f->sun_dir, x, y);
    float2 o = float2(dot(d, x), dot(d, y)) / h->reach;
    if (any(abs(o) > .995)) return 1;
    float z = -dot(d, pc.f->sun_dir) / h->reach;
    float2 at = (float2(h->sun & 1, h->sun >> 1) + o * .5 + .5) * TILE;
    // Nicht in die Nachbarkachel hinein
    at = clamp(at, float2(h->sun & 1, h->sun >> 1) * TILE + 1, float2(h->sun & 1, h->sun >> 1) * TILE + TILE - 1);
    // Fünf Stellen: So wird der Rand weich, und einzelne Haare verschwinden darin
    float3 m = T2[pc.sun_map].SampleLevel(S_LINEAR, at / MAP, 0).xyz * .28;
    m += T2[pc.sun_map].SampleLevel(S_LINEAR, (at + float2(1.6, .7)) / MAP, 0).xyz * .18;
    m += T2[pc.sun_map].SampleLevel(S_LINEAR, (at + float2(-.7, 1.6)) / MAP, 0).xyz * .18;
    m += T2[pc.sun_map].SampleLevel(S_LINEAR, (at + float2(-1.6, -.7)) / MAP, 0).xyz * .18;
    m += T2[pc.sun_map].SampleLevel(S_LINEAR, (at + float2(.7, -1.6)) / MAP, 0).xyz * .18;
    if (m.x < 1e-3) return 1;
    // Die Haare als gleichmäßige Schicht um ihre mittlere Tiefe
    float mid = m.y / m.x, wide = sqrt(max(m.z / m.x - mid * mid, 1e-5)) * 1.73;
    float share = saturate((z - mid + wide) / (2 * wide));
    return exp(-m.x * share * glow);
}

[shader("compute")] [numthreads(8, 8, 1)]
void hair_shade(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    if (any(float2(id.xy) >= f->res)) return;
    float z = T2[pc.depth].Load(int3(id.xy, 0)).x;
    if (z <= 0) return;
    float3 p = world_of(f, (float2(id.xy) + .5) * f->res_inv, z);
    float glow = 0, k = 1;
    [loop]
    for (uint n = 0; n < pc.count; n++) {
        Hair* h = pc.all + pc.first + n;
        float3 d = p - h->mid;
        if (dot(d, d) > sq(h->reach) * 1.5) continue;
        // In hellem Haar wandert das Licht von einem zum nächsten, statt darin zu enden
        if (glow == 0) glow = is_kind(T2[pc.material].Load(int3(id.xy, 0)).w, K_FUR) ? .75 : 1.2;
        k *= through(h, p, glow);
    }
    if (k > .998) return;
    float4 lit = rw_load(pc.sun_light, id.xy);
    RW[pc.sun_light][id.xy] = float4(lit.x * k, lit.yzw);
}
