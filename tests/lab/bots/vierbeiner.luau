-- scene: vierbeiner
-- time: 95
-- Schaut der Vorführung zu und misst: rutschen Füße, die stehen, sinkt einer ein, fährt ein Unterschenkel durch Fels?
-- Danach steigt der Reiter ab und wieder auf.
local SHANK = {
    horse = { "cannon_l", "cannon_r", "cannonh_l", "cannonh_r" },
    wolf = { "carpus_l", "carpus_r", "tarsus_l", "tarsus_r" },
}
local last, slide, deep, seen, legs, bad, step = {}, 0, 0, {}, 0, 0, "down"
local slider, sinker = "", ""

local function measure(e, kind, name)
    -- Weiter weg von der Kamera genügt den Füßen die Ebene unter dem Körper
    if e.clip == "die" or dist(e.pos, cam.pos) > 40 then
        last[name] = nil
        return
    end
    local own = last[name] or {}
    last[name] = own
    for i, f in e:feet() do
        local o = own[i]
        -- Versatz eines stehenden Fußes gegenüber der Stelle, auf die er gesetzt wurde
        if f.down and o and dist(o, f.pos) > slide then
            slide, slider = dist(o, f.pos), `{name}, foot {i}, {e.pace}`
        end
        own[i] = if f.down then o or f.pos else nil
        local under = world:ground(f.pos.x, f.pos.z) - f.pos.y
        if under > deep then
            deep, sinker = under, `{name}, foot {i}, {e.pace}`
        end
        local knee = e:bone(SHANK[kind][i])
        local way = f.pos - knee
        local len = vector.magnitude(way)
        local hit = world:ray(knee, way / len, len)
        legs += 1
        if hit and len - hit.dist > 0.06 then bad += 1 end
    end
    seen[e.pace] = true
end

return function()
    local horse, rider = world:find("pferd"), world:find("reiter")
    local t = time.now
    if t < 1 then return {} end
    measure(horse, "horse", "horse")
    for i, f in vier.wolves do
        measure(f.e, "wolf", "wolf" .. i)
    end
    if slide > 0.01 then fail(`a standing foot slides {math.floor(slide * 1000) / 10} cm ({slider})`) end
    if deep > 0.05 then fail(`a foot sinks {math.floor(deep * 1000) / 10} cm into the ground ({sinker})`) end
    if t < 2 and not rider.mounted then fail("the rider does not sit on the horse") end
    if t < 70 then return {} end
    for _, p in { "stand", "walk", "trot", "canter", "gallop" } do
        if not seen[p] then fail(`nobody was seen in {p}`) end
    end
    if vier.attacks == 0 then fail("the pack never attacked") end
    if vier.howls == 0 then fail("the pack never howled") end
    local through = bad / legs * 100
    if through > 0.3 then fail(`{math.floor(through * 100) / 100} % of all lower legs pass through rock`) end
    -- Absteigen, wieder aufsteigen
    if step == "down" and not rider.mounted then step = "up" end
    if step == "up" and rider.mounted then step = "on" end
    if step == "on" and rider.seated >= 1 then
        pass(
            `feet slide {math.floor(slide * 1e5) / 100} mm, sink {math.floor(deep * 1000) / 10} cm at most, `
                .. `{math.floor(through * 100) / 100} % of lower legs in rock, `
                .. `{vier.attacks} attacks, {vier.howls} howls`
        )
    end
    return { use = math.floor(t * 2) % 2 == 0 }
end
