// Aussehen eines Bildpunkts: Boden, ferne Pflanzen oder Gegenstand, dann Nässe. Ergebnis sind die Bilder für das Licht.
#pragma once
#include "decals.slang"
#include "geometry_lists.slang"
#include "material_contact.slang"
#include "material_crown.slang"
#include "material_dirt.slang"
#include "material_fabric.slang"
#include "material_face.slang"
#include "material_foliage.slang"
#include "material_glow.slang"
#include "material_groom.slang"
#include "material_ground.slang"
#include "material_moss.slang"
#include "material_object.slang"
#include "material_paint.slang"
#include "material_road.slang"
#include "material_scars.slang"
#include "material_snow.slang"
#include "material_stack.slang"
#include "material_wear.slang"
#include "material_weather.slang"
#include "material_wet.slang"
#include "pane_kind.slang"
#ifdef OWN
#include "own_material.slang"
#endif

/// Gegenstände, Figuren und Berge: alle Schritte in ihrer Reihenfolge
void object(inout Work w, VOut v) {
#ifdef OWN
    const bool bare = true; // ohne Lage ist mit einem Shader des Spiels der Normalfall
#else
    const bool bare = RICH;
#endif
    if (bare && (w.m.flags & M_PLAIN) != 0)
        plain_base(w);
    else
        object_base(w, v);
    // Vor allem, was darauf liegt: Eine Lage oder eine Schramme darf den Schimmer wieder nehmen
    if ((w.m.flags & M_CLOTH) != 0) w.special = 1;
    if (RICH && (w.m.flags & M_PAINT) != 0) paint(w, v);
    if (RICH && (w.m.flags & M_FABRIC) != 0) fabric_base(w, v);
    float schroff = 0;
    if ((w.m.flags & M_MOUNTAIN) != 0 && w.dist < 900) schroff = mountain(w, v);
    if ((w.m.flags & M_ROAD) != 0) road(w, v);
    if ((w.m.flags & M_LAYER_B) != 0 && v.color.a > .004) object_second(w, v);
    if (RICH && w.m.stack_n > 0) stack(w, v);
#ifdef OWN
    own_shade<Whose.THING>(w, v);
#endif
    if (w.m.folds > 0 && w.dist < 26) folds(w, v);
    if (w.m.wear > 0) wear(w, v);
    if (w.i->scars != 0) scars(w, v);
    if (w.m.moss > 0 && w.dist < 160)
        grow(w.f, w.s, v.place, w.n, w.wx, w.wy, v.color.r, w.m.moss, w.dist, w.i->snow > .05 ? .75 : .12,
            smoothstep(160, 110, w.dist));
    w.s.ao *= v.color.r;
    w.s.base *=
        lerp(.82, 1.18, v.color.b) * lerp(float3(1), w.i->tint.rgb, w.i->tint.a) * varied(w);
    if ((w.m.flags & M_RUNES) != 0) runes(w, v);
    if ((w.m.flags & M_EMBER) != 0) ember(w, v);
    w.emissive += w.m.emissive * w.i->glow * (w.m.glow_mask < 0 ? sq(v.color.b) : lerp(1, w.s.mask, w.m.glow_mask));
    snow_cover(w, v, schroff);
    if ((w.m.flags & M_GEM) != 0) gem(w, v);
}

/// Der Boden: entweder ist der Bildpunkt selbst einer, oder er liegt auf dem Fuß eines Dings. Nur ein Aufruf, damit der
/// Shader klein bleibt
void stand(inout Work w, inout VOut v, bool soil) {
    if (!STUCK && !soil) return;
    soil = soil || !STUCK;
    Foot foot = {};
    float near = 0, cover = soil ? 1 : touch(w, v, foot);
    if (cover <= .004) return;
    if (!soil && !peeks(w.s.height, cover, 5)) {
        // Der Boden reicht nicht herauf, nur der Schatten vor seinem Rand, siehe touch_end()
        w.s.ao *= 1 - .45 * smoothstep(.12, .5, cover);
        return;
    }
    Own own = {};
    float4 color = v.color;
    if (soil)
        ground_near(w, v, near);
    else
        own = touch_begin(w, v, foot, cover);
    ground(w, v);
    if (soil) {
        ground_near_after(w, near);
        v.color = color;
    } else
        touch_end(w, v, own);
}

/// Ein Bildpunkt, von der Fläche bis zu den Bildern für das Licht
GOut shade(VOut v) {
    Frame* f = pc.f;
    Work w;
    w.f = f;
    spare(f);
    v.place = v.world - f->origin;
    w.i = f->instances + v.ids.x;
    w.m = f->materials[v.ids.y];
    float3 ng = v.geo;
    w.n = normalize(v.normal);
    w.view = f->cam - v.world;
    w.dist = length(w.view);
    if (w.m.relief > 0) {
        // Wo das Relief echt ist, braucht es keine Täuschung
        float k = 1 - relief_fade(f, w.m.relief, w.dist);
        w.m.a.pom *= w.m.a.relief > 0 ? k : 1;
        w.m.b.pom *= w.m.b.relief > 0 ? k : 1;
    }
    w.view /= w.dist;
    if (dot(ng, w.view) < 0) ng = -ng;
    // Blattkarten haben gemittelte Normalen, die nicht zur Drehrichtung passen müssen
    bool fur = (w.m.flags & M_FUR) != 0;
    if ((w.m.flags & M_TWO_SIDED) != 0 && !fur && dot(w.n, v.geo) < 0) w.n = -w.n;
    // Haare leuchten wie die Haut, auf der sie liegen
    if (fur) ng = w.n;
    w.bias = exp2(f->mip_bias);
    AWAY = w.dist;
    DITHER = blue2(f, uint2(v.pixel), 5).x;
    w.wx = v.dwx * w.bias;
    w.wy = v.dwy * w.bias;
    w.lx = v.dlx * w.bias;
    w.ly = v.dly * w.bias;
    w.t = normalize(v.tangent.xyz - w.n * dot(w.n, v.tangent.xyz));
    w.b = cross(w.n, w.t) * v.tangent.w;
    w.ux = v.dux * w.bias;
    w.uy = v.duy * w.bias;
    w.emissive = 0;
    w.sparkle = 0;
    w.sss = w.m.sss;
    w.special = 0;
    w.snowed = 0;
    w.geo = ng;
    bool soil = (w.m.flags & M_TERRAIN) != 0;
    if (soil) {
    } else if ((w.i->flags & I_WIND) != 0 && w.dist > 20 + 5 * DITHER
        && (w.m.flags & (M_UV_A | M_LAYER_B | M_OWN)) == 0)
        foliage_far(w, v); // Der Wechsel ist gestreut, sonst liefe er als Kante durch jeden Busch
    else if ((w.m.flags & M_BODY) != 0)
        body(w, v);
    else
        object(w, v);
    if ((w.i->flags & I_WIND) != 0 && w.m.sss > 0 && w.dist > 35) crown(w, v);
    if (w.i->dirt != 0) dirty(w, v);
    stand(w, v, soil);
#ifdef OWN
    if (soil) own_shade<Whose.GROUND>(w, v);
#endif
    if (STUCK && (f->decals_n != 0 || (w.i->flags >> 16 & 31) != 0)) decals(w, v);
    if (w.i->wet.x >= 1) wet_body(w, v);
    if (f->water_map != NONE) wet_shore(w, v);
    wet_falls(w, v);
    weathered(w, v);
    if (RICH) {
        paint_done(w, v);
        fabric_done(w, v);
    }
    // Normalen dürfen nicht hinter die Fläche zeigen
    float nv = dot(w.s.n, w.view);
    if (nv < .02) w.s.n = normalize(w.s.n + w.view * (.02 - nv));
    float3 way = v.tangent.xyz; // so liegen die Haare
    if (fur) w.special = K_FUR * 4;
    if (RICH && groom_of(w, v, way)) fur = true;
    if (w.m.pane > 0) {
        w.special = K_PANE * 4;
        w.sss = w.m.pane;
        w.sparkle = 0;
    }
    if (w.sparkle > 0) w.sparkle *= smoothstep(16, 2, w.dist);

    GOut o;
    o.albedo = float4(f->debug == 7 ? v.color.rgb : saturate(w.s.base), saturate(w.s.ao));
    o.normal = float4(oct_enc(w.s.n) * .5 + .5, oct_enc(w.geo) * .5 + .5);
    // Sonderform: 0 normal, bis .1 siehe K_SKIN in face.slang, .25 Stoff, .36 Scheibe, .5–1 Glitzern
    o.material = float4(clamp(w.s.rough, .035, 1), saturate(w.s.metal), saturate(w.sss),
        w.sparkle > 0 ? .5 + .5 * saturate(w.sparkle) : w.special * .25);
    float2 ndc = v.pixel * f->res_inv * 2 - 1;
    float4 pc0 = mul(f->vp_prev, float4(v.world + v.shift, 1));
    o.motion = (pc0.xy / pc0.w - (ndc - f->jitter * 2 * f->res_inv)) * .5;
    o.emissive = float4(fur ? normalize(way) * .5 + .5 : w.emissive, 0);
    return o;
}
