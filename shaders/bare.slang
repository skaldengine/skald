// Die Tiefe der Welt, bevor Bilder (cards.slang) hineinschreiben. Das nächste Bild fragt sie, wo sein Licht herkommt.
#include "common.slang"

/// Gegenstück: `Save` in crates/skald-render/src/frame/cards.rs
struct Save {
    uint src, dst;
    uint2 size;
};
[[vk::push_constant]] Save pc;

[shader("compute")] [numthreads(8, 8, 1)]
void bare(uint3 id: SV_DispatchThreadID) {
    if (all(id.xy < pc.size)) RW[pc.dst][id.xy] = T2[pc.src].Load(int3(id.xy, 0)).x;
}
