// Welches Aussehen zeichnet welche Funktion? Nur hier wird das entschieden: Ein neues braucht eine Zahl `L_…` in
// effect_types.slang, eine Funktion, die ein `Look` in eine Farbe verwandelt, und eine Zeile in `seen_as`.
#pragma once
#include "effect_look.slang"
#include "effect_look_more.slang"
#ifdef OWN
#include "own_spark.slang"
#endif

/// Farbe mit Deckkraft malgenommen, a = 0 leuchtet nur
float4 seen_as(Look v) {
#ifdef OWN
    if (v.own != 0) {
        float4 h = pc.f->own[v.own];
        if (h.x > 0) return own_spark(v, h);
    }
#endif
    switch (uint(v.k.x + .5)) {
    case L_SMOKE: return smoke(v);
    case L_GLOW: return glow(v, false);
    case L_CHUNK: return chunk(v);
    case L_SPARK: return glow(v, true);
    case L_FLAME: return flame(v);
    case L_DROP: return speck(v, true);
    case L_LEAF: return leaf(v);
    case L_FLASH: return flash(v);
    case L_STAR: return star(v);
    case L_SHARD: return shard(v);
    case L_PAPER: return paper(v);
    case L_BUBBLE: return bubble(v);
    default: return speck(v, false);
    }
}
