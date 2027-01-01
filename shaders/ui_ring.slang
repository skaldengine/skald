#pragma once

float ring_edge(float radius, float soft, float pixel) {
    return max(soft > 0 ? soft : min(radius * .04, pixel * 1.4), 1e-3);
}
