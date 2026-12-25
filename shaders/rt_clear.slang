#define WITH_CLEAR
#include "rt.slang"

[shader("compute")] [numthreads(8, 8, 1)]
void lighting_clear(uint3 id: SV_DispatchThreadID) { light_at(id); }
