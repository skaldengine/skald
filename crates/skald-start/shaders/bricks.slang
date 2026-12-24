// Bricks: a wall without a texture, clean, mossy or shot through. Three shaders from one file.
//
// materials.toml:
//     [wall]
//     shader = "bricks"
//
//     [old_wall]
//     shader = "bricks:mossy"
//
//     [ruin]
//     shader = "bricks:ruined"
//     values = { broken = 0.5 }
// In a script, to swap them on one thing:
//     house:paint{ wall = "ruin" }
#pragma variant mossy MOSS
#pragma variant ruined MOSS HOLES

struct Values {
    float3 clay = float3(.45, .16, .09); // colour of the bricks
    float3 mortar = float3(.42, .39, .35); // colour between them
    float2 size = float2(.25, .08); // of a brick, in metres
    float joint = .01; // width of the gaps, in metres
#if MOSS
    float3 moss = float3(.09, .14, .03); // colour of the moss
    float grown = .5; // 0 to 1, how much moss there is
#endif
#if HOLES
    float broken = .35; // 0 to 1, how many bricks are missing
#endif
}

/// Where on the wall: x along it, y up. Bricks of every second row are moved by half
float2 on_wall(Point p, Values v, out float2 brick) {
    float3 a = abs(p.rest);
    float2 q = a.y > max(a.x, a.z) ? p.local.xz : a.x > a.z ? p.local.zy : p.local.xy;
    q /= v.size;
    q.x += fmod(abs(floor(q.y)), 2) * .5;
    brick = floor(q);
    return frac(q);
}

void surface(inout Surface s, Point p, Values v) {
    float2 brick, at = on_wall(p, v, brick);
    // Distance to the nearest gap, in metres, never finer than a pixel
    float2 rim = min(at, 1 - at) * v.size;
    float gap = 1 - smoothstep(v.joint * .5, v.joint * .5 + max(.004, p.pixel()), min(rim.x, rim.y));
    float each = random(float3(brick, 3)), grain = fbm(p.local * 40);
    s.color = lerp(v.clay * (.65 + .6 * each) * (.8 + .4 * grain), v.mortar * (.75 + .5 * grain), gap);
    s.rough = lerp(.75, .95, gap);
    s.metal = 0;
    s.ao *= 1 - gap * .45;
#if MOSS
    // It likes gaps, and what faces up
    float likes = fbm(p.world * 2.3) + gap * .25 + saturate(p.normal.y) * .3;
    float moss = smoothstep(1 - v.grown, 1.12 - v.grown, likes);
    s.color = lerp(s.color, v.moss * (.6 + .9 * grain), moss);
    s.rough = lerp(s.rough, 1, moss);
#endif
}

#if HOLES
// Only this variant has a `hole`. The other walls stay closed for the engine, and as cheap as any wall
bool hole(Point p, Values v) {
    float2 brick;
    on_wall(p, v, brick);
    // Bricks fall in groups, and single ones around them
    float group = noise(float3(brick * v.size * 1.3, 5)), alone = random(float3(brick, 9));
    return group * .75 + alone * .25 < v.broken * .8;
}
#endif
