// Waves on a pool: every cell follows its four neighbours, and whatever falls in pushes a dip into it.
struct Values {
    float2 at = float2(.5, .5); // where something falls in, 0 to 1 across the pool
    float drop = 0; // how deep it pushes, 0 is nothing
    float calm = .985; // what is left of a wave after each step
}

// x is the height of the wave, y its height one step before
float4 cell(Cell c, Values v) {
    float around = c.near(-1, 0).x + c.near(1, 0).x + c.near(0, -1).x + c.near(0, 1).x;
    float h = (around * .5 - c.old.y) * v.calm;
    h = lerp(h, -v.drop, smoothstep(.05, 0, length(c.uv.xy - v.at)) * (v.drop > 0 ? 1 : 0));
    return float4(h, c.old.x, 0, 0);
}
