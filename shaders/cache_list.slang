// Lichtspeicher aufräumen und die Zellen wählen, die in diesem Bild neu beleuchtet werden.
#include "cache_cell.slang"

struct Push {
    Frame* f;
};
[[vk::push_constant]] Push pc;

[shader("compute")] [numthreads(64, 1, 1)]
void cache_list(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    Indirect* g = f->indirect;
    // Jedes Bild die halbe Tabelle
    uint s = id.x + (f->number & 1) * (CACHE_N / 2);
    if (g->keys[s] == 0) return;
    uint age = f->number - g->seen[s];
    if (age > 600) {
        g->keys[s] = 0;
        // Wer den Platz als Nächster bekommt, soll das alte Licht nicht finden
        g->cells[s].light = 0;
        return;
    }
    if (age > 4) return;
    InterlockedAdd(g->now->used, 1);
    // Wer noch kaum Licht kennt, kommt zuerst
    float n = f16tof32(g->cells[s].light.y >> 16);
    uint r = seed_of(uint2(s, 7), f->number, 9);
    float share = float(CACHE_LIT) * .8 / max(float(g->last->used), 1);
    if (n >= 4 && rnd(r) > share) return;
    uint at;
    InterlockedAdd(g->now->list, 1, at);
    if (at < CACHE_LIT) g->list[at] = s;
}
