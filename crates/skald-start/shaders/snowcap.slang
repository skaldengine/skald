// Snow cap: snow, moss, ash or sand on everything that faces up, first on ledges and in the hollows of the texture.
//
// materials.toml:
//     [roof]
//     a = { set = "rock", size = 2 }
//     shader = "snowcap"
//     values = { amount = 0.5, color = [0.12, 0.2, 0.04], rough = 0.95, cover = "" }     # this is moss
// For snow in the whole scene the engine has `snow_cover` in [env], and `moss` for materials.
struct Values {
    float amount = .5; // 0 is nothing, 1 also covers steep faces
    float3 color = float3(.85, .9, .96);
    float rough = .8;
    float patches = 1.5; // per metre
    Image cover; // name of a texture set for it, or nothing
}

void surface(inout Surface s, Point p, Values v) {
    if (v.amount <= 0) return;
    float up = (p.normal.y + s.normal.y) * .5;
    // Patches finer than a pixel would only flicker, so they fade
    float torn = (fbm(p.world * v.patches, 4) - .45) * .5 * saturate(1.5 - p.pixel() * v.patches * 4);
    float there = smoothstep(0, .12, up + torn - lerp(1.25, -.1, v.amount));
    s.color = lerp(s.color, v.color * v.cover.wrap(p, 1.5).rgb, there);
    s.normal = normalize(lerp(s.normal, v.cover.wrap_normal(p, 1.5), there * .8));
    s.rough = lerp(s.rough, v.rough, there);
    s.metal *= 1 - there;
    s.ao = lerp(s.ao, 1, there * .5);
}
