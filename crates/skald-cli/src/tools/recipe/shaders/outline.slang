// Outline: a line around the things the game marks. What can be used, who is a friend, who has the ball.
//
// scenes/start.toml:
//     [[screen]]
//     shader = "outline"
//     at = "before"
// In a script, any entity:
//     chest.mark = 1       -- 1, 2 and 3 each have a colour, 0 takes it away again
// Or in the scene, for good: mark = 2 in its [[entity]]. What hangs on it, like a sword, belongs to it.
struct Values {
    float3 one = float3(1, .8, .3); // colour of mark 1
    float3 two = float3(.3, .8, 1); // colour of mark 2
    float3 three = float3(1, .2, .15); // colour of mark 3 and above
    float width = 2; // of the line, in pixels
    float glow = 1.5; // how bright the line is, 1 = white paper
    float fill = .08; // how much the thing itself takes the colour
    float reach = 60; // no lines beyond, in metres
}

float3 ink(uint mark, Values v) { return mark == 1 ? v.one : mark == 2 ? v.two : v.three; }

float3 screen(Pixel p, Values v) {
    uint here = p.mark_at(p.uv);
    if (here > 0) return lerp(p.color, ink(here, v) * p.white * .5, v.fill);

    // The line lies outside, around the thing: is a marked one close by?
    uint near = 0;
    float2 spot = p.uv;
    for (int k = 0; k < 8; k++) {
        float2 way = rotate(float2(1, 0), k * 45);
        for (int far = 1; far <= 2; far++) {
            float2 at = p.uv + way * p.texel * v.width * far / 2;
            uint m = p.mark_at(at);
            if (m > near) {
                near = m;
                spot = at;
            }
        }
    }
    if (near == 0) return p.color;
    // Something in front of it covers the line as well
    float there = p.distance_at(spot);
    if (p.distance < there * .97) return p.color;
    return lerp(p.color, ink(near, v) * p.white * v.glow, smoothstep(v.reach, v.reach * .8, there));
}
