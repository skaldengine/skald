#pragma once
#include "decals.slang"
#include "geometry_shared.slang"
#include "leaf_light.slang"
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

void object(inout Work w, VOut v) {
#ifdef OWN
    const bool bare = true;
#else
    const bool bare = RICH;
#endif
    if (BARE || bare && (w.m.flags & M_PLAIN) != 0)
        plain_base(w);
#ifdef OWN_PAINTS
    else if (painted_whole(w.m.flags))
        plain_base(w);
#endif
    else
        object_base(w, v);
#ifdef OWN_PAINTS
    if ((w.m.flags & (M_UV_A | M_CUT)) == (M_UV_A | M_CUT)) w.special = LEAF * 4;
#endif
    if (!BARE && (w.m.flags & M_CLOTH) != 0) w.special = 1;
    if (RICH && (w.m.flags & M_PAINT) != 0) paint(w, v);
    if (RICH && (w.m.flags & M_FABRIC) != 0) fabric_base(w, v);
    float crag = 0;
    if (!BARE && (w.m.flags & M_MOUNTAIN) != 0 && w.dist < 900) crag = mountain(w, v);
    if (!BARE && (w.m.flags & M_ROAD) != 0 && (w.m.flags & M_LAYER_B) != 0) road(w, v);
    if (!BARE && (w.m.flags & M_LAYER_B) != 0 && v.color.a > .004) object_second(w, v);
    if (RICH && w.m.stack_n > 0) stack(w, v);
#ifdef OWN
    own_shade<Whose.THING>(w, v);
#endif
    if (!BARE && w.m.folds > 0 && w.dist < 26) folds(w, v);
    if (!BARE && w.m.wear > 0) wear(w, v);
    if (!BARE && w.i.scars != 0) scars(w, v);
    if (!BARE && w.m.moss > 0 && w.dist < 160)
        grow(w.f, w.s, v.place, w.n, w.wx, w.wy, v.color.r, w.m.moss, w.dist, w.i.snow > .05 ? .75 : .12,
            smoothstep(160, 110, w.dist));
    w.s.ao *= v.color.r;
    w.s.base *=
        lerp(.82, 1.18, v.color.b) * lerp(float3(1), w.i.tint.rgb, w.i.tint.a) * varied(w);
    if (!BARE && (w.m.flags & M_RUNES) != 0) runes(w, v);
    if (!BARE && (w.m.flags & M_EMBER) != 0) ember(w, v);
    w.emissive += w.m.emissive * w.i.glow * (w.m.glow_mask < 0 ? sq(v.color.b) : lerp(1, w.s.mask, w.m.glow_mask));
    if (!BARE) snow_cover(w, v, crag);
    if (!BARE && (w.m.flags & M_GEM) != 0) gem(w, v);
}

void stand(inout Work w, inout VOut v, bool soil) {
    if (!STUCK && !soil) return;
    soil = soil || !STUCK;
    Foot foot = {};
    float near = 0, cover = soil ? 1 : touch(w, v, foot);
    if (cover <= .004) return;
    if (!soil && !peeks(w.s.height, cover, 5)) {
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

#ifdef OWN_ROAD
static const uint NO_ROAD = 0;
#else
static const uint NO_ROAD = M_ROAD;
#endif
#ifdef OWN_PAINTS
static const uint NO_CUT = 0;
#else
static const uint NO_CUT = M_CUT;
#endif
static const uint NEVER_BARE = M_TERRAIN | M_LAYER_B | M_CLOTH | M_MOUNTAIN | NO_ROAD | M_RUNES | M_EMBER | M_GEM
    | M_FUR | NO_CUT | M_BODY | M_RICH;
GOut shade(VOut v) {
    Scene f = view(pc.f);
    Work w;
    w.f = f;
    spare(f);
    v.place = v.world - f.origin;
    w.i = view(f.instances, v.ids.x);
    w.m = f.materials[v.ids.y];
    if (BARE) w.m.flags &= ~NEVER_BARE;
    w.sizes = sizes(w);
    float3 ng = v.geo;
    w.n = normalize(v.normal);
    w.view = f.cam - v.world;
    w.dist = length(w.view);
    if (!BARE && w.m.relief > 0) {
        float k = 1 - relief_fade(f, w.m.relief, w.dist);
        w.m.a.pom *= w.m.a.relief > 0 ? k : 1;
        w.m.b.pom *= w.m.b.relief > 0 ? k : 1;
    }
    w.view /= w.dist;
    if (dot(ng, w.view) < 0) ng = -ng;
    bool fur = !BARE && (w.m.flags & M_FUR) != 0;
    if ((w.m.flags & M_TWO_SIDED) != 0 && !fur) w.n = to_seen_side(w.n, v.geo, keeps_normal(w.m.pane));
    if (fur) ng = w.n;
    w.bias = exp2(f.mip_bias);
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
    w.cover = NOTHING_ON_IT;
    w.geo = ng;
    bool soil = !BARE && (w.m.flags & M_TERRAIN) != 0;
    if (soil) {
    } else if (!BARE && (w.i.flags & I_WIND) != 0 && w.dist > 20 + 5 * DITHER
        && (w.m.flags & (M_UV_A | M_LAYER_B | M_OWN)) == 0)
        foliage_far(w, v);
    else if (!BARE && (w.m.flags & M_BODY) != 0)
        body(w, v);
    else
        object(w, v);
    if (!STILL && (w.i.flags & I_WIND) != 0 && w.m.sss > 0 && w.dist > 35) crown(w, v);
    if (!BARE && w.i.dirt != 0) dirty(w, v);
    stand(w, v, soil);
#ifdef OWN
    if (soil) own_shade<Whose.GROUND>(w, v);
#endif
    if (STUCK && (f.decals_n != 0 || (w.i.flags >> 16 & 31) != 0)) decals(w, v);
    if (!BARE && w.i.wet.x >= 1) wet_body(w, v);
    if (f.water_map != NONE) wet_shore(w, v);
    wet_falls(w, v);
    weathered(w, v);
    if (RICH) {
        paint_done(w, v);
        fabric_done(w, v);
    }
    float nv = dot(w.s.n, w.view);
    if (nv < .02) w.s.n = normalize(w.s.n + w.view * (.02 - nv));
    float3 way = v.tangent.xyz;
    if (fur) w.special = K_FUR * 4;
    if (keeps_normal(w.m.pane)) w.special = any(w.special == float3(0, LEAF, K_STAY) * 4) ? LEAF_KEPT * 4 : w.special;
    if (RICH && groom_of(w, v, way)) fur = true;
    if (!BARE && w.m.pane > 0) {
        w.special = K_PANE * 4;
        w.sss = w.m.pane;
        w.sparkle = 0;
    }
    if (w.sparkle > 0) w.sparkle *= smoothstep(16, 2, w.dist);

    GOut o;
    o.albedo = float4(f.debug == 7 ? v.color.rgb : saturate(w.s.base), saturate(w.s.ao));
    o.normal = float4(oct_enc(w.s.n) * .5 + .5, oct_enc(w.geo) * .5 + .5);
    o.material = float4(clamp(w.s.rough, .035, 1), saturate(w.s.metal), saturate(w.sss),
        w.sparkle > 0 ? .5 + .5 * saturate(w.sparkle) : w.special * .25);
    o.motion = motion_of(f, v);
    o.emissive = float4(fur ? normalize(way) * .5 + .5 : w.emissive, 0);
    return o;
}
