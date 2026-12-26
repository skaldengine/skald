local S = {
    hero = world:find("hero"),
    watchman = world:find("guard"),
    sword = world:find("sword"),
    second = world:find("second"),
    stone = world:find("stone"),
    RING = 8.4,
    place = "silence", -- silence, fight, finish
    phase = 1,
    tilt = 0,
    n = {},
}
function S.count(was) S.n[was] = (S.n[was] or 0) + 1 end
return S
