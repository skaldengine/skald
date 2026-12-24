// Erste Runde des Glättens: Alle Nachbarn liegen in der Kachel und ringsum, deshalb liest sie jeden nur einmal.
#define POOLED
#include "denoise_atrous.slang"

[shader("compute")] [numthreads(8, 8, 1)]
void atrous_near(uint3 id: SV_DispatchThreadID, uint3 tile: SV_GroupID, uint3 at: SV_GroupThreadID,
    uint index: SV_GroupIndex) {
    for (uint i = index; i < TILE * TILE; i += 64) NEAR[i] = near_of(tile_at(pc.f, tile.xy, i));
    GroupMemoryBarrierWithGroupSync();
    SPOT = at.xy;
    even_out(int2(id.xy));
}
