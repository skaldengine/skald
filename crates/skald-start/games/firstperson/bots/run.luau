-- scene: start
-- time: 120
-- Bot for `skald test`: the whole way through the works. It fails when it gets stuck, or reaches the end without the
-- cores.
local hero = world:find("hero")
local score = require("skald/score")
local parts = require("skald/parts")
local player = require("skald/player")
local me = player.of(hero)

-- Points to run to. `go`: keys on the way, `wait`: a condition before it starts, `hop`: jump until as high as `high`
local WAY = {
    { at = v3(-3.7, 0, -7.4) },
    { at = v3(-3.7, 0, -8.9), hop = true, high = 0.8 },
    { at = v3(-4.9, 0, -8.7), hop = true, high = 1.7 },
    { at = v3(-1.7, 0, -7.9) },
    { look = v3(-1.7, 1, -8.9), go = { use = true }, till = function() return parts.on("knob1") end },
    { at = v3(0, 0, -9.0), wait = function() return world:find("door1").pos.y > 1.9 end },
    { at = v3(0, 0, -13.6), go = { sprint = true } },
    { at = v3(0, 0, -17.6), go = { sprint = true, crouch = true } },
    { at = v3(0, 0, -21.6), go = { sprint = true } },
    { at = v3(-1.3, 0, -23.4), go = { sprint = true } },
    { gap = true },
    { at = v3(0, 0, -48.8), go = { sprint = true } },
    { at = v3(0.4, 0, -51.2), go = { sprint = true } },
    { at = v3(4.2, 0, -51.9), go = { sprint = true } },
    { at = v3(1.4, 0, -58.5), go = { sprint = true } },
    { at = v3(0, 0, -63.4), go = { sprint = true } },
    { at = v3(0, 0, -65.2) },
    { at = v3(0, 0, -67), wait = function() return world:find("lift").pos.y < 0.2 end },
    { at = v3(0, 0, -71.8), wait = function() return world:find("lift").pos.y > 5.9 end },
    { at = v3(0, 0, -75.5), wait = function() return not parts.of("beam1", "hurt").on end, go = { sprint = true } },
    { at = v3(0, 0, -78.6), wait = function() return not parts.of("beam2", "hurt").on end, go = { sprint = true } },
    { at = v3(0, 0, -83), go = { crouch = true } },
    { at = v3(0, 0, -88.6), go = { sprint = true } },
}
local k, since, step = 1, 0, 0

on("goal", function()
    if score.get("cores") < 3 then fail(`only {score.get("cores")} cores at the end`) end
    pass(`out after {math.floor(time.now)} s, {score.get("cores")} cores, {score.get("falls")} falls`)
end)

-- Look there, at most 5 degrees in a frame
local function look(at, o)
    local want = yaw_to(hero.pos, at)
    o.look_x = -clamp(wrap(want - me.view.yaw), -5, 5)
    return o
end
-- Over the gap: along the left panels, across, along the right ones
local function gap()
    local p, s = hero.pos, me.move.state
    if p.z < -46.6 and hero.grounded then return nil end
    local side = if p.z > -32.8 then -1.15 elseif p.z > -41.6 then 1.15 else 0
    local at = v3(side, 0, p.z - (if s == "air" then 1.6 else 3))
    local o = look(at, { y = 1, sprint = true })
    if s == "ground" and p.z < -25.5 then o.jump = true end
    if s == "wall" and (me.move.side < 0 and p.z < -32.8 or me.move.side > 0 and p.z < -41.6) then o.jump = true end
    -- Pushed off: keep away from the wall it came from
    return o
end
return function(dt)
    local w = WAY[k]
    if not w then return {} end
    since += dt
    if since > 14 then fail(`stuck at {hero.pos} on the way to point {k}`) end
    if hero.pos.y < -4 then since = 0 end
    local o = {}
    if w.gap then
        o = gap()
        if o then return o end
        k, since = k + 1, 0
        return {}
    end
    if w.look then
        if w.till() then
            k, since = k + 1, 0
            return {}
        end
        step += 1
        look(w.look, o)
        o.use = step % 20 == 0
        return o
    end
    if w.wait and not w.ready then
        if not w.wait() then return {} end
        w.ready = true
    end
    if vector.magnitude(flat(hero.pos - w.at)) < 0.35 and hero.pos.y >= (w.high or -9) then
        k, since = k + 1, 0
        return {}
    end
    for key, v in w.go or {} do
        o[key] = v
    end
    step += 1
    if w.hop and hero.pos.y < w.high then o.jump = step % 40 < 15 end
    look(w.at, o)
    local off = math.abs(wrap(yaw_to(hero.pos, w.at) - me.view.yaw))
    o.y = if off < 25 then 1 else 0
    return o
end
