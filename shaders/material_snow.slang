// Schnee, der sich von selbst auf alles legt, was nach oben zeigt.
#pragma once
#include "material_layers.slang"
#include "roof.slang"

/// Eine der mitgelieferten Schneetexturen als Lage
Layer snow_layer(uint base, uint norm, uint orm, float tile) {
    Layer l;
    l.base = base;
    l.norm = norm;
    l.orm = orm;
    l.tile = tile;
    l.tint = 1;
    l.rough = 1;
    l.metal = 0;
    l.bump = 1;
    l.pom = 0;
    l.hex = -1;
    l.bump_far = 0;
    return l;
}
/// `schroff`: Felsrippen, an denen nichts liegen bleibt
void snow_cover(inout Work w, VOut v, float schroff) {
    bool never = (w.m.flags & M_NO_SNOW) != 0;
    if (SPARE_DRY && never) return;
    float cover = w.i->snow * w.m.snow_scale;
    Air* a = w.f->air;
    // Das Rauschen der Schneegrenze reicht 114 m weit: Tiefer unten zählt nur, was das Ding selbst trägt
    bool low = SPARE_DRY && v.place.y + 114 <= a->snow_line;
    if ((a->on & AIR_WEATHER) != 0) {
        // Unter Dächern bleibt es frei, oberhalb der Schneegrenze liegt immer etwas, im Wind stärker verweht
        if (cover > 0) cover *= open_sky(w.f, v.world + w.n * .1);
        float grenze = low ? 0 : v.place.y + (fbm3(v.place * .006, 4) - .5) * 260 - a->snow_line;
        cover = max(cover, smoothstep(0, 140, grenze) * min(w.m.snow_scale, 1));
    }
    if (cover > 0 && !never) {
        float3 sp = w.i->skinned != nullptr ? v.local : v.place;
        float2 p = sp.xz;
        float foot = w.i->skinned != nullptr ? foot_of(w.lx, w.ly) : foot_of(w.wx, w.wy);
        float up = lerp(w.n.y, w.s.n.y, .35) + (w.s.height - .5) * -.25 + (fbm_seen(sp * 5, 3, foot * 5) - .5) * .55
            + (v.color.r - 1) * .4 - schroff;
        float k = smoothstep(1.02 - cover * .85, 1.22 - cover * .85, up);
        // Grün ab 5/255: Schnee erzwungen. Darunter 0–4/255: unter einem Dach, dort bleibt es schneefrei
        k = v.color.g < .0177 ? k * saturate(1 - v.color.g * 63.75) : max(k, v.color.g);
        // Ganz verdeckt nimmt er nur noch das Glitzern mit
        if (k > .003 && !peeks(w.s.height, k, 3)) {
            w.sparkle = 0;
        } else if (k > .003) {
            Layer sl = snow_layer(w.f->snow_base, w.f->snow_norm, w.f->snow_orm, .9);
            Surf q = fetch(sl, p * sl.tile, w.wx.xz * sl.tile, w.wy.xz * sl.tile);
            q.n = normalize(w.n + float3(q.n.x, 0, q.n.y) * .7);
            k = height_blend(w.s.height, q.height, k, 3);
            w.sparkle = q.mask * k;
            w.snowed = k;
            w.s = mix_surf(w.s, q, k);
            w.sss = max(w.sss * (1 - k), .55 * k);
            w.emissive *= 1 - k;
        }
    }
}
