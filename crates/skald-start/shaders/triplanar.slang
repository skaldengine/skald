// Triplanar: two textures on anything without UVs, one on the sides, one on all that faces up. No tile is seen twice.
//
// materials.toml, both are texture sets like in `a = { set = … }`:
//     [cliff]
//     shader = "triplanar"
//     values = { side = "rock", top = "moss" }
struct Values {
    Image side; // texture set of the sides
    Image top; // texture set of what faces up
    float size = 2; // edge of a tile, in metres, 0.2 to 20
    float amount = .5; // how much is covered by the upper one, 0 to 1
    float soft = .12; // width of the border, 0.01 to 0.5
    float mixed = .5; // how much a second, larger layer breaks the tiles, 0 to 1
    float relief = 1; // strength of the relief, 0 to 3
}

void surface(inout Surface s, Point p, Values v) {
    float size = max(v.size, .01);
    // The same picture once more, larger and moved, in soft patches: that is what hides the tiles
    float other = smoothstep(.35, .65, fbm(p.local / size * .6, 3)) * v.mixed;
    float3 shift = float3(3.7, 1.9, 5.3) * size;
    float4 a = lerp(v.side.wrap(p, size), v.side.wrap(p, size * 1.7, shift), other);
    float4 b = lerp(v.top.wrap(p, size * .8), v.top.wrap(p, size * 1.4, shift), other);
    float4 am = v.side.wrap_orm(p, size), bm = v.top.wrap_orm(p, size * .8);

    // The upper one begins in the hollows of the lower one
    float up = p.normal.y + (.5 - a.a) * .5 + (noise(p.local * 1.3) - .5) * .4;
    float edge_of = lerp(1.2, -.4, v.amount);
    float t = smoothstep(edge_of - v.soft, edge_of + v.soft, up);

    s.color *= lerp(a.rgb, b.rgb, t);
    float4 m = lerp(am, bm, t);
    s.ao *= m.x;
    s.rough = m.y;
    s.metal = m.z;
    float3 na = v.side.wrap_normal(p, size, v.relief), nb = v.top.wrap_normal(p, size * .8, v.relief);
    s.normal = normalize(lerp(na, nb, t));
}
