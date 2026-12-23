// Dasselbe Licht wie rt.slang für Szenen mit Glas oder Aufklebern: Schatten werden farbig, Spiegelbilder und Abpraller
// sehen beides. Eigener Shader, weil diese Strahlen sonst auch dort Zeit kosten, wo es nichts davon gibt.
#define WITH_CLEAR
#include "rt.slang"

[shader("compute")] [numthreads(8, 8, 1)]
void lighting_clear(uint3 id: SV_DispatchThreadID) { light_at(id); }
