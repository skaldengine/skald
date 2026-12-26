-- scene: modes
-- time: 110
-- Plays both runners at once, each with a device of its own, and tests what the building blocks promise: joining,
-- split screen, springs, plates, doors, checkpoints, dying, moving stones, score, phases, other views, leaving.
local health = require("skald/health")
local parts = require("skald/parts")
local score = require("skald/score")

local died, back, checks, picked = 0, 0, 0, 0
on("died", function(ev)
    died += 1
    if ev.kind ~= "fall" then fail(`{ev.who.name} died of {ev.kind}, only a fall was planned`) end
end)
on("back", function() back += 1 end)
on("checkpoint", function() checks += 1 end)
on("picked", function() picked += 1 end)

local stones, spikes = world:all("modes_stone"), world:all("modes_spikes")
local function lifted() return parts.of(stones[1], "door").k > 0.99 end
local function calm()
    local s = parts.of(spikes[1], "hurt")
    local t = s.t % 2.9
    return t > 1.05 and t < 1.7
end
-- One runner: points on the way (`on`: a thing that moves) and what to wait for there.
-- `s` = −1 for the left one, 1 for the right one
local function way(s, falls)
    local ferry = world:find(if s < 0 then "ferry1" else "ferry2")
    local x = s * 1.1
    local list = {
        { at = v3(x, 0, -4.4), near = 0.6 },
        { at = v3(s * 1.8, 0, -12.2), near = 0.3, stay = lifted },
        { at = v3(s * 0.45, 0, -15.3) },
        { at = v3(s * 0.45, 0, -21.6) },
        { at = v3(s, 0, -25.0), stay = calm },
        { at = v3(s, 0, -28.6) },
        { at = v3(x, 0, -31.7), stay = function() return ferry.pos.z > -34.0 end },
        { on = ferry, near = 0.35, stay = function() return ferry.pos.z < -40.3 end },
        { at = v3(x, 0, -43.0) },
        { at = v3(0, 0, -48.4), near = 0.8 },
    }
    -- One of them walks off the edge behind the checkpoint and has to come back there
    if falls then
        table.insert(list, 5, { at = v3(8, 0, -22.4), near = 3, till = function() return back > 0 end })
    end
    return list
end
local ways = { way(-1), way(1, true) }
local at, since = { 1, 1 }, { 0, 0 }

local function run(k, dt)
    local p = modes.players.list[k].player
    local e, w = p.e, ways[k][at[k]]
    since[k] += dt
    if since[k] > 16 then fail(`runner {k} is stuck at {e.pos} on the way to point {at[k]}`) end
    if not w then return {} end
    local to = if w.on then w.on.pos else w.at
    local far = dist(e.pos, to)
    if w.till then
        if w.till() then
            at[k], since[k] = at[k] + 1, 0
        elseif not e.grounded and e.pos.y < 42 then
            return {}
        end
    elseif far < (w.near or 0.4) and (e.grounded or at[k] == 1) then
        if not w.stay or w.stay() then at[k], since[k] = at[k] + 1, 0 end
        return {}
    end
    local d = vector.normalize(flat(to - e.pos))
    local ahead = dir_of(p.view.yaw)
    local fast = clamp(far / 0.5, 0.25, 1)
    return { x = vector.dot(d, vector.cross(ahead, UP)) * fast, y = vector.dot(d, ahead) * fast }
end

local function expect(ok, text)
    if not ok then fail(text) end
end
-- After the race: the first runner is alone and tries every view
local KINDS = { "first", "shoulder", "top", "side", "third" }
local step, t = "join", 0
local first, from = nil, nil
return function(dt)
    local list, g = modes.players.list, modes.game
    t += dt
    if step == "join" then
        if #list == 2 then
            step = "race"
            return {}
        end
        local tap = math.floor(time.now * 5) % 2 == 0
        return { keys = { use = tap and #list == 0 }, pad1 = { use = tap and #list == 1 } }
    elseif step == "race" then
        if g.name == "wait" or g.name == "ready" then return { keys = {}, pad1 = {} } end
        if g.name == "race" then return { keys = run(1, dt), pad1 = run(2, dt) } end
        -- Both saw their own picture
        local x1, _, w1, h1 = ui:view(1)
        local x2, _, w2 = ui:view(2)
        local halves = w1 < ui.width * 0.52 and math.abs(w1 - w2) < 4 and x2 > x1 + w1 * 0.9
        expect(halves, `the screen is not split: {w1}, {w2}`)
        expect(h1 > 1000, `the halves should be as high as the screen, not {h1}`)
        for k, p in list do
            local d = dist(cam:view(k).pos, p.player.e.pos)
            expect(d < 9, `the camera of runner {k} is {d} m away from them`)
            -- To the screen and back through the picture that lies there
            local chest = p.player.e.pos + UP
            local x, y, seen, ahead = ui:project(chest, k)
            local eye, dir = ui:ray(x, y)
            expect(seen and ahead, `runner {k} is not in the own picture`)
            local off = vector.dot(vector.normalize(chest - eye), dir)
            expect(off > 0.999, `the ray through the picture of runner {k} misses them, {off}`)
        end
        expect(died == 1 and back == 1, `one fall was planned, there were {died} and {back} came back`)
        expect(checks == 2, `{checks} checkpoints instead of 2`)
        local sum = score.get("coins", list[1].player.e) + score.get("coins", list[2].player.e)
        expect(sum == picked and picked >= 8, `{picked} coins picked, {sum} counted`)
        expect(health.of(list[1].player.e).hp == 3, "the first runner was hurt")
        modes.players.leave(list[2])
        step, t = 1, 0
        return {}
    end
    if type(step) ~= "number" then return {} end
    local p = list[1].player
    if t < 0.1 then
        expect(#list == 1 and select(3, ui:view(1)) == ui.width, "the picture is still split after one has left")
    end
    if not first or first ~= step then
        first, from = step, p.e.pos
        p:change(KINDS[step])
    end
    if t > 1.2 then
        local d, far = dist(from, p.e.pos), vector.magnitude(cam.pos - p.e.pos)
        expect(d > 0.6, `in the view "{KINDS[step]}" the runner moved only {d} m`)
        expect(far < (if KINDS[step] == "first" then 2.2 else 26), `the view "{KINDS[step]}" is {far} m away`)
        step, t = step + 1, 0
        if step > #KINDS then
            pass(`race over after {score.clock("race").text}, {picked} coins, all views`)
        end
    end
    -- To the middle of the island and back, so that nobody leaves it
    local to = v3(0, 0, if step % 2 == 1 then -44 else -50)
    local d = vector.normalize(flat(to - p.e.pos))
    local side = p.kind == "side"
    local yaw = p.view.yaw
    local ahead = dir_of(yaw)
    return {
        keys = {
            x = if side then 0.6 else vector.dot(d, vector.cross(ahead, UP)) * 0.8,
            y = if side then 0 else vector.dot(d, ahead) * 0.8,
        },
    }
end
