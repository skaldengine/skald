#pragma once

struct Cover {
    float left, most, top;
};
static const Cover NOTHING_ON_IT = { 1, 0, 0 };

Cover covered(Cover c, float k, float share, float top) {
    if (k > .5) c.top = top;
    c.most = max(c.most, k);
    c.left *= 1 - share;
    return c;
}
bool paint_shows(Cover c, float dice) { return smoothstep(.5, 1, c.most) <= dice; }
float metal_on_paint(Cover c, float metal, float below) { return max(metal - below * c.left, 0); }
