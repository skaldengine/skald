// rt_many.slang für Szenen mit Glas oder Aufklebern, siehe rt_clear.slang
#define WITH_CLEAR
#define MANY
#define lighting_sparse lighting_many_clear
#include "rt_sparse.slang"
