#pragma once

float sun_kept(float was, float now, float mean, float spread, float n) {
    was = clamp(was, mean - spread * 1.1 - .03, mean + spread * 1.1 + .03);
    return lerp(was, now, max(1 / (n + 1), .07));
}
