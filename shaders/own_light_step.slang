// Eigene Beleuchtung eines Spiels: `light` tritt an die Stelle dessen, was composite.slang aus Material und Licht
// macht. Nur in der Fassung mit OWN_LIGHT.
#pragma once
#include "brdf.slang"
#include "composite_surface.slang"
#include "own_light.slang"

/// c: was die Engine daraus macht. e: leuchtet selbst. t: Entfernung
float3 own_lit(Frame* f, Pixel s, float3 e, float3 c, int2 px, float t) {
    own::Lit l;
    l.color = s.albedo;
    l.normal = s.n;
    l.rough = s.rough;
    l.metal = s.metal;
    l.ao = s.ao;
    l.lit = saturate(lum(s.sun));
    // Hinter farbigem Glas ist sie bunt. Bei Haut heißt der Wert auf der abgewandten Seite etwas anderes
    l.sun = f->sun_color / PI * (l.lit > .01 ? s.sun / l.lit : float3(1));
    l.sun_dir = f->sun_dir;
    float nv = max(dot(s.n, s.v), .02);
    if (is_kind(s.special, K_SKIN) || is_kind(s.special, K_HAIR)) {
        // Dort steht statt der Spiegelung, was von den Lampen ankommt
        if (dot(s.n, f->sun_dir) <= 0) l.lit = 0;
        l.around = s.diff * s.ao + s.spec / PI;
        l.mirror = 0;
        l.metal = 0;
    } else {
        l.around = s.diff * s.ao;
        float so = saturate(pow(nv + s.ao, exp2(-16 * s.rough - 1)) - 1 + s.ao);
        l.mirror = s.spec * env_brdf(lerp(float3(.04), s.albedo, s.metal), s.rough, nv) * so;
    }
    // Fell, Lack und Stoff legen dort ab, wie ihre Fasern und Flocken liegen
    bool other = is_kind(s.special, K_FUR) || is_kind(s.special, K_PAINT) || is_fabric(s.special);
    l.glow = other ? float3(0) : e;
    l.usual = c;
    l.world = s.p;
    l.view = s.v;
    l.eye = f->cam;
    l.distance = t;
    l.uv = (float2(px) + .5) * f->res_inv;
    l.id = px;
    l.white = 1 / max(f->exposure * pc.expo[0], 1e-9);
    l.time = f->time;
    for (uint k = 0; k < pc.styles; k++) {
        float4 h = f->own[pc.style + k]; // Shader, erste Zeile seiner Werte, frei, Stärke
        if (h.x == 0) continue;
        float3 n = own_light_of(f, uint(h.x), uint(h.y), l);
        if (all(isfinite(n))) l.usual = lerp(l.usual, clamp(n, 0, 6e4), h.w);
    }
    return l.usual;
}
