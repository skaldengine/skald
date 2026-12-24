// Retro: large pixels, few colours and a woven pattern between them, like an old console. Over the whole picture.
//
// scenes/start.toml:
//     [[screen]]
//     shader = "retro"
//     values = { size = 5, tones = 5 }
struct Values {
    float size = 4; // of a pixel, in pixels of the screen
    float tones = 6; // steps of each colour
    float weave = 1; // 0 leaves hard bands between the steps
    float rows = .15; // how dark the gaps between the lines of the screen are
}

// The order in which 4 × 4 pixels change to the next tone
static const float WOVEN[16] = { 0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5 };

float3 screen(Pixel p, Values v) {
    float size = max(v.size, 1), top = max(v.tones, 2) - 1;
    float2 block = floor(float2(p.id) / size);
    float3 c = saturate(p.at((block + .5) * size * p.texel));
    int2 b = int2(block) & 3;
    float woven = (WOVEN[b.y * 4 + b.x] + .5) / 16 - .5;
    c = floor(c * top + .5 + woven * v.weave) / top;
    // The last row of every block is a little darker
    float row = frac((float(p.id.y) + .5) / size);
    return saturate(c) * (row > 1 - 1 / size && size >= 3 ? 1 - v.rows : 1);
}
