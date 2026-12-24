// Game of Life: cells that live and die on a wall or floor, and glow. Also shows how a script reads a cell.
//
// In a scene:
//     [[compute]]
//     name = "life"
//     shader = "life"
//     size = [128, 128]
//     rate = 8
//     wrap = true
//
// In materials.toml, for anything with a uv of its own, such as a square screen:
//     [life_wall]
//     a = { tint = [0.02, 0.02, 0.03] }
//     shader = "life"
//     values = { light = [0.4, 6.0, 1.5] }
//
// In a script:
//     world:compute("life", { touch = v3(0.5, 0.5, 0.03) })   -- wakes the cells there, z = 0 ends it
//     local alive = (world:cell("life", 64, 64) or 0) > 0.5   -- the cell in the middle

struct Values {
    Grid life; // the [[compute]] with this name
    float3 light = float3(.4, 6, 1.5); // colour of a living cell
    float3 touch; // place in the grid, 0 to 1, and how far around it cells wake up
    float seed = .3; // how many live at the beginning
}

// x is 1 while it lives, y fades after its death
float4 cell(Cell c, Values v) {
    float3 dice = float3(c.id.xy, c.number * .37);
    if (c.first) return float4(random(dice) < v.seed ? 1 : 0, 0, 0, 0);
    int around = 0;
    for (int k = 0; k < 9; k++)
        if (k != 4) around += c.near(k % 3 - 1, k / 3 - 1).x > .5 ? 1 : 0;
    bool lives = around == 3 || around == 2 && c.old.x > .5;
    if (v.touch.z > 0 && length(c.uv.xy - v.touch.xy) < v.touch.z) lives = random(dice) < .5;
    return float4(lives ? 1 : 0, lives ? 1 : c.old.y * .8, 0, 0);
}

void surface(inout Surface s, Point p, Values v) {
    float2 at = p.uv * float2(v.life.size.xy);
    float4 c = v.life.cell(int2(floor(at)));
    float2 q = abs(frac(at) - .5);
    // Seen from afar a cell is smaller than a pixel: then it has no rim
    float w = max(length(p.dux), length(p.duy)) * v.life.size.x;
    float body = lerp(smoothstep(.46, .40, max(q.x, q.y)), .8, saturate(w * 2 - .5));
    s.glow += v.light * body * (c.x + c.y * c.y * .15);
    s.rough = .3;
}
