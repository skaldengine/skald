-- scene: karte
-- time: 75
-- Bot for `skald test`: watches one round of the camera. It fails if fewer than 200 things move, if one of them flies
-- away or sinks, or if the groves do not come and go.
local came, went, here, most = 0, 0, 0, 0
on("zone", function(z)
    if z.here then
        came, here = came + 1, here + 1
    else
        went, here = went + 1, here - 1
    end
    most = math.max(most, here)
end)

local before, still = {}, {}
local next_look = 1
return function()
    if time.now < next_look then return {} end
    next_look += 1
    local all, moved = world:all("moving"), 0
    for _, e in all do
        local p = e.pos
        if p ~= p or vector.magnitude(flat(p)) > 40 then fail(`{e.name} {e.id} left the circle: {p}`) end
        if p.y < world:ground(p.x, p.z) - 0.6 then fail(`{e.id} sank into the ground at {p}`) end
        if before[e.id] and vector.magnitude(p - before[e.id]) > 0.05 then moved += 1 end
        before[e.id] = p
    end
    if #all < 200 then fail(`only {#all} moving things`) end
    -- Loose stones may rest between two throws
    if next_look > 3 and moved < 180 then fail(`only {moved} of {#all} things moved within a second`) end
    if time.now > 62 then
        if came < 5 or went < 5 then fail(`{came} groves came and {went} left, expected at least five each`) end
        if most > 5 then fail(`{most} groves at once, they do not leave`) end
        pass(`{#all} things moving, {came} groves came, {went} left`)
    end
    return {}
end
