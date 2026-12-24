// Halo: a wide, soft line of light around the things the game marks, whatever their shape. For what is chosen or holy.
//
// scenes/start.toml, one step finds the way to the nearest edge, the other draws the light:
//     [[screen]]
//     name = "edges"
//     shader = "halo"
//     at = "before"
//     picture = { size = 0.5, format = "numbers" }
//     repeat = 7
//     limit = 0.8
//     [[screen]]
//     shader = "halo"
//     at = "before"
// In a script, any entity:
//     chest.mark = 1       -- 1, 2 and 3 each have a colour, 0 takes it away again
// For a thin, hard line take `outline`, it needs only one step.
struct Values {
    Picture edges; // written by `draw`, read by `screen`
    float3 one = float3(1, .75, .25); // colour of mark 1
    float3 two = float3(.2, .7, 1); // colour of mark 2
    float3 three = float3(1, .15, .1); // colour of mark 3 and above
    float width = 18; // of the light, in pixels of a picture 1080 pixels high, 2 to 60
    float power = 1.5; // how bright it is, 1 = white paper, 0 to 6
    float beat = .25; // how much it breathes, 0 to 1
}

// Each pixel learns where the nearest marked one is: its place, its mark and how far from the camera it is
float4 draw(Pixel p, Values v) {
    if (p.turn == 0) {
        uint m = p.mark_at(p.uv);
        return m > 0 ? float4(p.uv, float(m), p.distance_at(p.uv)) : float4(-1);
    }
    // It asks neighbours that are 32 pixels away, then 16, then 8. After seven turns everybody within 60 pixels knows
    int hop = 1 << max(p.turns - 1 - p.turn, 0);
    float4 best = -1;
    float least = 1e9;
    for (int k = 0; k < 9; k++) {
        float4 o = p.old_cell(p.id + int2(k % 3 - 1, k / 3 - 1) * hop);
        if (o.z <= 0) continue;
        float2 d = (o.xy - p.uv) * p.size;
        float l = dot(d, d);
        if (l < least) {
            least = l;
            best = o;
        }
    }
    return best;
}

float3 screen(Pixel p, Values v) {
    if (v.edges.size.x == 0 || p.mark_at(p.uv) > 0) return p.color;
    float4 near = v.edges.cell(int2(p.uv * float2(v.edges.size)));
    // Something in front of it covers the light as well
    if (near.z <= 0 || p.distance < near.w * .97) return p.color;
    float far = length((near.xy - p.uv) * p.size) * 1080 / p.size.y / max(v.width, 1);
    float light = exp(-far * far * 4) * .6 + smoothstep(.16, .06, far) * .6;
    float3 ink = near.z < 1.5 ? v.one : near.z < 2.5 ? v.two : v.three;
    return p.color + ink * p.white * light * v.power * (1 - v.beat * (.5 + .5 * sin(p.time * 3)));
}
