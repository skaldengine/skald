-- The eight figures and how they move. `walk` runs for everybody: with the keys of a person and with the thoughts of
-- the computer, on the server and on the computer of the person whose man it is. What it remembers is in `e.net`.
local net = require("skald/net")
local B = data("balance")
local M = { list = {}, of = {}, SIDE = { blue = 1, red = -1 } } -- blue plays to the right
local LANES = { v3(-9, 0, 0), v3(-3, 0, -5.5), v3(-3, 0, 5.5) } -- where they stand at the beginning, for blue

for team, side in M.SIDE do
    for n = 0, 3 do
        local e = world:find(`{team}_{n}`)
        local home = if n == 0 then v3(B.keeper.out - B.pitch.long, 0, 0) else LANES[n]
        local m = {
            e = e, team = team, side = side, n = n, keeper = n == 0, home = v3(home.x * side, 0, home.z * side),
            cool = 0, press = 0, order = nil, -- only the server uses these
        }
        table.insert(M.list, m)
        M.of[e] = m
    end
end
table.sort(M.list, function(a, b) return a.e.name < b.e.name end) -- the same order everywhere

local shown = world:find("ball")
-- The ball comes through the air and he could reach it: then `shoot` is a volley and no slide
local function in_the_air(e) return shown.pos.y > 0.45 and shown.pos.y < 2.3 and dist(shown.pos, e.pos) < 1.3 end

local function slides(m, dt)
    local e, f = m.e, m.e.net
    f.slide = math.max(0, f.slide - dt / B.slide.secs)
    e.vel = dir_of(f.way) * B.slide.speed * (0.3 + 0.7 * f.slide)
    if f.slide == 0 then f.down = math.max(f.down, B.slide.rest) end
end
-- c: { x, y, sprint, shoot (held), tap (just pressed), pass (just pressed) }. x and y are the stick, y = 1 is up
function M.walk(m, c, dt)
    local e, f = m.e, m.e.net
    f.down = math.max(0, f.down - dt)
    if f.slide > 0 then return slides(m, dt) end
    local phase = net.state.phase
    if f.down > 0 or phase == "kickoff" or phase == "over" then
        e.vel, f.wind = v3(), 0
        return
    end
    local has = net.state.holder == e
    local way = v3(c.x, 0, -c.y)
    local much = vector.magnitude(way)
    if much > 1 then
        way, much = way / much, 1
    end
    if has and c.shoot then
        f.wind = math.min(1, f.wind + dt / B.shot.draw)
    elseif f.wind > 0 then
        -- Let go: that is the shot. Who lost the ball in the meantime has nothing to kick
        if has then
            e:play("shot", { fade = 0.04 })
            if net.server then m.order = { "shot", way, f.wind } end
        end
        f.wind = 0
    elseif c.tap and in_the_air(e) then
        e:play("shot", { fade = 0.04 })
        if net.server then m.order = { "volley", way } end
    elseif c.tap and not has then
        f.slide, f.way = 1, wrap(if much > 0.2 then yaw_to(v3(), way) else e.yaw)
        e.yaw = f.way
        e:play("slide", { fade = 0.05 })
        return
    end
    if c.pass then
        if has then e:play("pass", { fade = 0.04 }) end
        if net.server then m.order = { if has then "pass" else "change", way } end
    end
    local pace = if c.sprint then B.man.run else B.man.walk
    if has then pace *= B.man.dribble end
    if f.wind > 0 then pace *= 0.7 end
    e.vel = way * pace * (c.pace or 1)
    if much > 0.1 then turn(e, yaw_to(v3(), way), B.man.turn, dt) end
end
-- What a person presses, for `walk`
function M.keys(input)
    return {
        x = input.x,
        y = input.y,
        sprint = input:down("sprint"),
        shoot = input:down("shoot"),
        tap = input:pressed("shoot"),
        pass = input:pressed("pass"),
    }
end
-- Everybody else of the team, without the keeper
function M.mates(m)
    local all = {}
    for _, q in M.list do
        if q.team == m.team and q ~= m and not q.keeper then table.insert(all, q) end
    end
    return all
end
-- The nearest to a place among those for whom `fits(q)` is true, and how far away he is
function M.nearest(pos, fits)
    local best, near = nil, 1e9
    for _, q in M.list do
        local d = dist(q.e.pos, pos)
        if d < near and fits(q) then
            best, near = q, d
        end
    end
    return best, near
end

return M
