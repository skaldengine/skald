-- scene: start
-- time: 90
-- Bot for `skald test`: up the stairs, over the bridge, down on the slab, over the rocks and through under the bridge.
-- It fails when the hero is not at the height where a character has to be.
local DECK = 2.34 -- top of the bridge above the ground

local hero = world:find("hero")
local lift = world:find("lift")
local soil = world:ground(13, 17)

-- Where to go, how high the hero has to be there, and what to wait for
local way = {
    { at = v3(5.6, 0, 17), high = 0 },
    { at = v3(9.9, 0, 17), high = 1.8 },
    { at = v3(12, 0, 17), high = DECK, on = "bridge" },
    { at = v3(16.6, 0, 17), high = DECK, on = "bridge" },
    { at = v3(18.2, 0, 17), wait = function() return lift.pos.y > soil + DECK - 0.05 end, on = "lift" },
    { at = v3(18.2, 0, 20.6), wait = function() return lift.pos.y < soil + 0.1 end, high = 0 },
    { at = v3(14.0, 0, 21.3), high = 0.7, slack = 0.35 },
    { at = v3(13.6, 0, 18.4), high = 0 },
    { at = v3(13.6, 0, 17), high = 0 },
    { at = v3(13.6, 0, 14), high = 0 },
}
local k, since = 1, 0

return function(dt)
    local w = way[k]
    if w.wait and not w.wait() then return {} end
    since += dt
    if since > 14 then fail(`stuck on the way to point {k} at {hero.pos}`) end
    if dist(hero.pos, w.at) < 0.25 then
        local high = hero.pos.y - soil
        if w.high and math.abs(high - w.high) > (w.slack or 0.12) then
            fail(`{high} m above the ground at point {k}, expected {w.high}`)
        end
        if w.on and (hero.ground == nil or hero.ground.name ~= w.on) then fail(`not standing on the {w.on}`) end
        k, since = k + 1, 0
        if not way[k] then pass(`climbed everything in {math.floor(time.now)} s`) end
        return {}
    end
    -- Input is relative to the camera
    local d, ahead = vector.normalize(flat(w.at - hero.pos)), vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead) }
end
