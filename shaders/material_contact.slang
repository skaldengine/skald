// Wo ein Ding auf dem Boden steht: Der Boden kriecht an ihm hoch, sein Fuß ist feucht und schmutzig, oben liegt Laub
// und Staub. Umgekehrt sammelt sich neben ihm, was herumliegt. Karte des Bodens: contact_map.slang
#pragma once
#include "contact_map.slang"
#include "material_layers.slang"
#include "material_weather.slang"

/// Was das Ding selbst war, während der Boden an derselben Stelle ausgerechnet wird. Nur was sich dabei ändert: Eine
/// Kopie von allem füllt die Register, das Material wird danach neu gelesen
struct Own {
    Surf s;
    float3 n, wx, wy, emissive, place, world;
    float sss, sparkle, special, snowed;
    float4 color;
    float cover;
};

/// Fuß und Oberseite eines Dings. Liefert, wie sehr der Boden es hier bedeckt, 0 = gar nicht
float touch(inout Work w, VOut v, out Foot foot) {
    foot = {};
    View<Contact> c = view(w.f.contact);
    if (!given(w.f.contact) || w.m.contact <= 0 || given(w.i.skinned) || (w.i.flags & I_WIND) != 0) return 0;
    float2 h = contact_height(w.f, v.world.xz);
    float d = v.world.y - h.x;
    // Weit darunter liegt ein anderes Stockwerk, ein wenig darunter nur der Fehler der Karte
    if (h.x <= NO_GROUND || d < -1.2 || d > 40) return 0;
    float amount = w.m.contact * contact_share(w.f, v.world.xz, c.size.y), up = w.n.y;
    float px = foot_of(w.wx, w.wy), big = fbm_seen(v.place * .9 + 4, 3, px * .9);
    float mid = vnoise_seen(v.place * 5.3 + 7, px * 5.3), fine = vnoise_seen(v.place * 19, px * 19);
    float reach = c.reach * (.25 + 1.6 * big);
    // Oben liegt, was fällt: in Mulden mehr als auf Kanten
    float flat = smoothstep(.62, .92, up + (w.s.n.y - up) * .6);
    float hollow = (1 - v.color.r) * .8 + (1 - w.s.ao) * .5 + (.5 - w.s.height) * .5;
    float litter = 0;
    if (c.litter > 0) litter = flat * saturate(c.litter * 1.6 - .62 + (big - .5) * 2.6 + hollow + (mid - .5) * .7);
    if (c.dust > 0) {
        float k = c.dust * amount * smoothstep(.25, .95, w.s.n.y) * saturate(.55 + (big - .5) * 1.6 + hollow * .6);
        w.s.base = lerp(w.s.base, c.dust_color * (.85 + .3 * fine), k * .8);
        w.s.rough = lerp(w.s.rough, .95, k);
        w.s.metal *= 1 - k;
    }
    if (d > reach * 1.4 && litter <= .01) return 0;
    foot = contact_foot(w.f, v.world.xz, h);
    d = max(d, 0) * max(foot.n.y, .5);
    // Spritzer und aufsteigende Feuchte, mit unruhigem Rand
    float low = smoothstep(1, .1, d / max(reach, .01) + (mid - .5) * .35 + (fine - .5) * .12) * amount;
    if (low > .01) {
        MaterialView g = view(w.f.materials, foot.mat);
        float dirt = saturate(low * c.dirt * (1.25 - w.s.height * .7) + low * low * c.dirt * .3);
        float3 earth = g.mean * .55 * (.75 + .5 * fine);
        w.s.base = lerp(w.s.base, lerp(w.s.base * float3(.62, .56, .50), earth, .45), dirt);
        w.s.rough = lerp(w.s.rough, .85, dirt * .5);
        soak(w, saturate(low * low * c.damp * (1.3 - .5 * fine)));
    }
    // Der Boden selbst: auf Schrägen weit hinauf, an steilen Seiten nur als schmaler Saum. Eine flache Oberseite bleibt
    // frei, sonst verschwinden Trittsteine
    float lean = smoothstep(.15, .7, up) * smoothstep(1, .8, up);
    float creep = c.creep * lerp(.55, 2.4, lean) * lerp(1, .55, smoothstep(.85, .97, up)) * amount;
    creep *= .15 + 1.7 * big + .45 * (mid - .5);
    float t = creep <= .001 ? 0 : saturate(1.12 - d / creep);
    // Ganz unten immer, sonst steht das Ding mit einer sauberen Kante da
    t = max(t, smoothstep(.035, 0, d) * .9 * min(c.creep * 20, 1) * amount);
    // Unter frischem Schnee sieht niemand den Saum
    return max(t, litter * amount) * (1 - w.snowed);
}

/// Von hier an rechnet das Material den Boden aus, als läge er auf dem Ding
Own touch_begin(inout Work w, inout VOut v, Foot foot, float cover) {
    Own o;
    o.s = w.s;
    o.n = w.n;
    o.wx = w.wx;
    o.wy = w.wy;
    o.emissive = w.emissive;
    o.sss = w.sss;
    o.sparkle = w.sparkle;
    o.special = w.special;
    o.snowed = w.snowed;
    o.place = v.place;
    o.world = v.world;
    o.color = v.color;
    o.cover = cover;
    float d = clamp(v.world.y - foot.y, 0, .6);
    // Die Fläche in die Ebene klappen: So läuft das Muster ohne Naht und ohne Streifen vom Boden an der Wand hoch.
    // Geklappt wird nur entlang einer Achse, jeder Bildpunkt wählt eine nach der Normalen. Drehte sich die Richtung
    // mit der Normalen mit, zöge sich das Muster an runden Kanten zu Strudeln
    float3 a4 = w.n * w.n;
    a4 *= a4;
    float pick = frac(DITHER + .618) * (a4.x + a4.y + a4.z);
    float2 fold = pick < a4.x ? float2(sign(w.n.x), 0) : pick < a4.x + a4.z ? float2(0, sign(w.n.z)) : float2(0);
    v.place.xz -= fold * d;
    v.world.xz -= fold * d;
    w.wx.xz -= fold * w.wx.y;
    w.wy.xz -= fold * w.wy.y;
    w.m = w.f.materials[foot.mat];
    w.m.a.pom = 0;
    w.m.b.pom = 0;
    w.n = foot.n;
    v.color = float4(lerp(1, o.color.r, .7), foot.color.gb, 0);
    w.emissive = 0;
    w.sss = w.m.sss;
    w.special = 0;
    return o;
}
/// Boden und Ding zusammensetzen
void touch_end(inout Work w, inout VOut v, Own o) {
    Surf g = w.s, s = o.s;
    float3 flat = w.n;
    w.m = w.f.materials[v.ids.y];
    w.n = o.n;
    w.wx = o.wx;
    w.wy = o.wy;
    w.snowed = o.snowed;
    v.place = o.place;
    v.world = o.world;
    v.color = o.color;
    float k = height_blend(s.height, g.height, o.cover, 5);
    // Beide Formen laufen ineinander, das Korn des Bodens liegt darüber
    float3 n = normalize(lerp(w.n, flat, smoothstep(.45, 1, o.cover) * .75));
    g.n = normalize(n + (g.n - flat));
    // Eine Schicht hat eine Dicke: Vor ihrem Rand ist es dunkler
    s.ao *= 1 - .45 * smoothstep(.12, .5, o.cover) * (1 - k);
    w.s = mix_surf(s, g, k);
    w.sss = lerp(o.sss, w.sss, k);
    w.sparkle = lerp(o.sparkle, w.sparkle, k);
    w.emissive = o.emissive * (1 - k);
    w.special = k > .5 ? 0 : o.special;
}

/// Der Boden neben einem Ding: Laub und Erde sammeln sich, Moos findet Schatten, es bleibt feucht
void ground_near(inout Work w, inout VOut v, out float near) {
    near = 0;
    View<Contact> c = view(w.f.contact);
    if (!given(w.f.contact) || w.dist > 60) return;
    float2 h = contact_height(w.f, v.world.xz);
    if (h.x <= NO_GROUND || abs(v.world.y - h.x) > .6) return;
    near = saturate(h.y * 1.25 + (vnoise(v.place * 3.7) - .5) * .5 * smoothstep(0, .3, h.y));
    near *= smoothstep(60, 45, w.dist);
    v.color.g *= 1 - .4 * near * smoothstep(.05, .15, c.creep);
    v.color.b = saturate(v.color.b + near * .35);
}
/// Danach: feucht und dunkler im Winkel
void ground_near_after(inout Work w, float near) {
    if (near <= .01) return;
    View<Contact> c = view(w.f.contact);
    soak(w, near * near * c.damp * .8);
    w.s.ao *= 1 - .4 * near * near;
}
