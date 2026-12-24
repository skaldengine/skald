-- Who has the ball and what happens to it: dribbling, taking it away, kicking. Only the program that decides runs this.
local net = require("skald/net")
local men = require("men")
local ball = require("ball")
local B = data("balance")
local P, R = B.pitch, B.ball.radius
local M = { holder = nil, shot = 9 } -- shot: seconds since somebody shot

function M.heard(what, speed)
    net.send("heard", what, ball.pos, clamp(speed / 22, 0.05, 1))
end
-- The person who plays for this team and is nearest gets this man, unless one of them has him already
function M.hand(m)
    if m.keeper or m.who then return end
    local best, near = nil, 1e9
    for _, q in men.list do
        if q.team ~= m.team or not q.who or M.holder == q then continue end
        local d = dist(q.e.pos, m.e.pos)
        if d < near then best, near = q, d end
    end
    if not best then return end
    best.who.figure = m.e
    m.who, best.who = best.who, nil
    m.draw, m.give, m.waits = nil, nil, 0
end
function M.take(m)
    M.holder = m
    net.state.holder = if m then m.e else nil
    for _, q in men.list do
        q.press, q.waits = 0, 0
    end
    if m then M.hand(m) end
end
local function free() if M.holder then M.take(nil) end end

local function kicked(m, speed)
    free()
    m.cool = 0.35
    M.heard("ball", speed)
end
-- At the goal if he looks there roughly, otherwise where he looks. The stick up or down chooses the corner
local function shoot(m, way, wind, speed)
    local dir = if vector.magnitude(way) > 0.2 then vector.normalize(way) else dir_of(m.e.yaw)
    local lift = lerp(B.shot.lift[1], B.shot.lift[2], wind) + rand(-0.15, 0.15)
    speed = speed or lerp(B.shot.speed[1], B.shot.speed[2], wind)
    if dir.x * m.side > -0.25 then
        local z = if m.who then clamp(dir.z * 2.2, -1.6, 1.6) + rand(-1, 1) * (0.2 + 0.5 * wind) else m.aim or 0
        ball.kick(v3(m.side * P.long, 0, z), speed, lift)
        M.shot = 0
    else
        ball.kick(ball.pos + dir * 12, speed * 0.7, lift)
    end
    kicked(m, speed)
end
-- Rolls so that it still has some speed when it arrives, and a little ahead of him
local function send_to(m, q)
    local far = dist(ball.pos, q.e.pos)
    local to = q.e.pos + flat(q.e.vel) * clamp(far / 11, 0, 0.9)
    to = v3(clamp(to.x, 0.6 - P.long, P.long - 0.6), 0, clamp(to.z, 0.6 - P.wide, P.wide - 0.6))
    far = dist(ball.pos, to)
    local speed = clamp(math.sqrt(64 + 2 * B.ball.roll * far), B.pass.speed[1], B.pass.speed[2])
    ball.kick(to, speed)
    kicked(m, speed)
    q.waits = 1.6
    M.hand(q)
end
-- To the mate who is most in the direction of the stick
local function pass(m, way)
    if m.give then return send_to(m, m.give) end
    local dir = if vector.magnitude(way) > 0.2 then vector.normalize(way) else dir_of(m.e.yaw)
    local best, most = nil, 0.25
    for _, q in men.mates(m) do
        local to = flat(q.e.pos - ball.pos)
        local d = vector.magnitude(to)
        if d < 1.5 or d > B.pass.far then continue end
        local worth = vector.dot(to / d, dir) - math.abs(d - 8) * 0.012
        if worth > most then
            best, most = q, worth
        end
    end
    if best then return send_to(m, best) end
    ball.kick(ball.pos + dir * 10, 11)
    kicked(m, 11)
end
M.pass_to = send_to

-- With the ball at the foot one hears neither the boards nor the grass
local function along(what, speed)
    if what == "net" then M.heard(what, speed) end
end
-- He has it: the ball stays before his feet
local function dribble(h, dt)
    if h.e.net.down > 0 or dist(h.e.pos, ball.pos) > B.man.lose then return free() end
    local to = h.e.pos + dir_of(h.e.yaw) * 0.5
    ball.vel = flat(h.e.vel) + flat(to - ball.pos) * 10
    -- Out of the air it comes down at once, without hopping before his feet
    if ball.pos.y > R then ball.pos -= UP * math.min(ball.pos.y - R, 4 * dt) end
    ball.step(dt, along)
    if ball.goal then return free() end
    for _, q in men.list do
        local f = q.e.net
        local at = dist(q.e.pos, ball.pos)
        if q.team == h.team or q.keeper or q.cool > 0 or f.down > 0 or f.slide > 0 then
            q.press = 0
        elseif at < 0.95 then
            q.press += dt
            if q.press > B.man.steal then
                h.cool = 0.55
                M.heard("tackle", 6)
                return M.take(q)
            end
        else
            q.press = math.max(0, q.press - dt)
        end
    end
end
-- Nobody has it: the nearest who can reach it gets it. A hard shot only bounces off him
local function loose(dt)
    ball.step(dt, M.heard)
    if ball.goal then return end
    local fits = function(q) return not q.keeper and q.cool <= 0 and q.e.net.down <= 0 and q.e.net.slide <= 0 end
    local m, d = men.nearest(ball.pos, fits)
    if not m or d > B.man.reach or ball.pos.y > 1.9 then return end
    local speed = vector.magnitude(ball.vel - m.e.vel)
    if speed > 15 then
        if d > 0.42 then return end
        ball.vel = v3(ball.vel.x * -0.22, 1.5, ball.vel.z * 0.3 + rand(-2, 2))
        m.cool = 0.3
        M.heard("ball", speed * 0.5)
    elseif ball.pos.y < B.man.high then
        M.take(m)
    elseif d < 0.5 then
        ball.vel = flat(m.e.vel) - UP * 1.5 -- off the chest
    end
end
-- Somebody slides: he hits the ball, and who has it goes down
local function slides(m)
    if m.e.net.slide <= 0 or m.cool > 0 then return end
    local way = dir_of(m.e.net.way)
    if dist(m.e.pos + way * 0.55, ball.pos) > 0.8 or ball.pos.y > 0.6 then return end
    local h = M.holder
    if h and (h.team == m.team or h.keeper) then return end
    if h then
        h.e.net.down, h.e.net.wind = B.slide.trip, 0
        h.e:play("trip", { fade = 0.06 })
    end
    free()
    ball.vel = way * 7 + v3(rand(-1.5, 1.5), 1, rand(-1.5, 1.5))
    m.cool = 0.3
    M.heard("tackle", 14)
end
-- A person without the ball wants the man who is nearest to it
local function change(m)
    local who = m.who
    if not who then return end
    local q = men.nearest(ball.pos, function(q) return q.team == m.team and not q.keeper and (q == m or not q.who) end)
    if not q or q == m then return end
    who.figure = q.e
    q.who, m.who = who, nil
end

-- What the feet did in this frame, one after the other
function M.tick(dt)
    M.shot += dt
    for _, m in men.list do
        m.cool = math.max(0, m.cool - dt)
        local o = m.order
        m.order = nil
        if not o then continue end
        if o[1] == "shot" and M.holder == m then
            shoot(m, o[2], o[3])
        elseif o[1] == "pass" and M.holder == m then
            pass(m, o[2])
        elseif o[1] == "volley" and not M.holder and m.cool <= 0 then
            shoot(m, o[2], 0.35, 18)
        elseif o[1] == "change" then
            change(m)
        end
        m.give = nil
    end
    for _, m in men.list do
        slides(m)
    end
    local h = M.holder
    if not h then
        loose(dt)
    elseif not h.keeper then
        dribble(h, dt)
    end
end

return M
