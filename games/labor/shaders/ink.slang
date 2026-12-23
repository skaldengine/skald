// The picture as a drawing: lines where a surface ends or turns away, colours like watered ink.
struct Values {
    float3 ink = float3(.05, .04, .06); // colour of the lines
    float width = 1.5; // in pixels
    float wash = .45; // how much colour is lost
}

float3 screen(Pixel p, Values v) {
    float2 e = p.texel * v.width;
    float3 n = p.normal_at(p.uv);
    float turn = 0, jump = 0;
    for (int k = 0; k < 4; k++) {
        float2 at = p.uv + e * float2(k == 0 ? 1 : k == 1 ? -1 : 0, k == 2 ? 1 : k == 3 ? -1 : 0);
        turn = max(turn, 1 - dot(n, p.normal_at(at)));
        jump = max(jump, p.distance_at(at) / p.distance - 1);
    }
    float drawn = p.sky ? 0 : max(smoothstep(.2, .6, turn), smoothstep(.02, .06, jump));
    float grey = dot(p.color, float3(.3, .6, .1));
    float3 wash = lerp(p.color, float3(grey), v.wash);
    return lerp(wash, v.ink * p.white, drawn * smoothstep(60, 20, p.distance));
}
