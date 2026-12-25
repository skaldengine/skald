-- scene: takt
-- time: 60
-- Bot for `skald test`: watches the clock of stones for half a minute. It fails if a walker leaves its ring or stands
-- still, or if a loose stone leaves the bowl through the ground. What a step may cost is in budget.toml.
local start, far = {}, {}
local next_look = 1
return function()
    if time.now < next_look then return {} end
    next_look += 1
    for _, e in world:all("walker") do
        local r = vector.magnitude(flat(e.pos))
        if r < 5.5 or r > 16.5 then fail(`a walker left the rings, {r} m from the middle`) end
        start[e.id] = start[e.id] or e.pos
        far[e.id] = math.max(far[e.id] or 0, vector.magnitude(e.pos - start[e.id]))
    end
    local out = 0
    for _, e in world:all("loose") do
        local p = e.pos
        if p ~= p or p.y < world:ground(p.x, p.z) - 0.6 then fail(`a stone sank into the ground at {p}`) end
        if vector.magnitude(flat(p)) > 7 then out += 1 end
    end
    if time.now > 30 then
        local n = 0
        for id, d in far do
            n += 1
            if d < 4 then fail(`walker {id} got only {d} m far`) end
        end
        if n ~= 48 then fail(`{n} walkers, expected 48`) end
        if out > 40 then fail(`{out} of 200 stones left the bowl`) end
        pass(`48 walkers in their rings, {200 - out} of 200 stones in the bowl`)
    end
    return {}
end
