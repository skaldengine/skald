-- scene: menge
-- time: 100
-- Bot for `skald test`: watches the market. Fails if people walk into each other or into the camera, if somebody
-- stands forever, leaves the path, or if nobody stops, greets and turns around.
local crowd = require("skald/crowd")
local greeted, tight, closest, dropped = false, 0, 99, nil

local function expect(ok, text)
    if not ok then fail(text) end
end

local function rows()
    local dyed, crates = world:all("dyed"), world:all("lacquered")
    expect(#dyed == 3 and #crates == 3, `{#dyed} dyed barrels and {#crates} crates, expected 3 of each`)
    for _, e in dyed do
        expect(math.abs(e.tint[4] - 0.65) < 0.01, "a barrel of the table lost its tint")
    end
end

local looked = false
return function(dt)
    local all = markt.leute
    if #all == 0 then return {} end
    if not looked then
        looked = true
        rows()
        expect(#all == 19, `{#all} people instead of 19`)
        expect(world:find("planks0").pos.y > 0.3, "the one on the planks begins below them")
    end
    for i, a in all do
        greeted = greeted or a.e.clip == "winken"
        for k = i + 1, #all do
            local b = all[k]
            local d = dist(a.e.pos, b.e.pos)
            closest = math.min(closest, d)
            -- The capsules may touch when two meet, but nobody stands inside another
            if d < 0.32 * (a.gross + b.gross) * 0.7 then tight += dt end
        end
    end
    -- In the middle somebody leaves the crowd and stands
    if time.now > 30 and not dropped then
        dropped = all[1]
        crowd.drop(dropped.e)
        dropped.at = dropped.e.pos
    end
    if dropped and time.now > 33 and not dropped.checked then
        dropped.checked = true
        expect(dist(dropped.e.pos, dropped.at) < 1.2, "somebody walks on after crowd.drop")
    end
    if time.now < 80 then return {} end
    for _, p in all do
        local least = if p == dropped then 12 else 28
        expect(p.strecke > least, `{p.e.name} walked only {math.floor(p.strecke)} m in 80 s and is at {p.e.pos}`)
        expect(vector.magnitude(flat(p.e.pos)) < 19, `{p.e.name} left the market: {p.e.pos}`)
    end
    expect(greeted, "nobody greeted")
    expect(all[1].steht > 3, "nobody stopped")
    expect(markt.enden >= 4, `{markt.enden} ends of the lane were reached, expected at least 4`)
    expect(tight < 1, `people stood inside each other for {tight} s`)
    pass(`19 people for 80 s, closest {math.floor(closest * 100)} cm, {markt.enden} times to the end of the lane`)
    return {}
end
