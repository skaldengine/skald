// Waves on a pool, a floor or a shield: a stone falls in, rings run out and come back from the edge.
//
// In a scene:
//     [[compute]]
//     name = "waves"
//     shader = "waves"
//     size = [256, 256]
//     values = { across = 10 }
//
// In materials.toml, for a flat thing in the middle of the scene:
//     [pool]
//     a = { tint = [0.02, 0.06, 0.07] }
//     shader = "waves"
//     values = { across = 10 }
//
// In a script, each frame while something touches it, and once with a strength of 0 afterwards:
//     world:compute("waves", { hit = v3(ball.pos.x, ball.pos.z, 0.3) })
//     local height = world:cell("waves", 128, 128) or 0   -- in the middle, a few frames ago

struct Values {
    Grid waves; // the [[compute]] with this name
    float3 hit; // x and z in the world, and how hard
    float across = 10; // so many metres does the grid cover, around the middle of the world
    float width = .3; // of what falls in, in metres
    float calm = .99; // what is left of a wave after each step
}

// x is the height of the wave, y its height one step before
float4 cell(Cell c, Values v) {
    float around = c.near(-1, 0).x + c.near(1, 0).x + c.near(0, -1).x + c.near(0, 1).x;
    float h = (around * .5 - c.old.y) * v.calm;
    float2 at = (c.uv.xy - .5) * v.across - v.hit.xy;
    h += v.hit.z * .1 * smoothstep(v.width, 0, length(at));
    return float4(clamp(h, -2, 2), c.old.x, 0, 0);
}

void surface(inout Surface s, Point p, Values v) {
    float2 uv = p.world.xz / v.across + .5;
    float e = 1 / max(float(v.waves.size.x), 1);
    float x = v.waves.at(uv + float2(e, 0)).x - v.waves.at(uv - float2(e, 0)).x;
    float z = v.waves.at(uv + float2(0, e)).x - v.waves.at(uv - float2(0, e)).x;
    // Only the upper side is wet
    float top = smoothstep(.7, .9, p.normal.y);
    s.normal = lerp(p.normal, normalize(float3(-x, .06, -z)), top);
    s.rough = lerp(s.rough, .04, top);
}
