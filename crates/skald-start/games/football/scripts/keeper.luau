-- The two keepers. The computer always plays them: they stand between ball and goal, dive, catch, and throw it out.
local men = require("men")
local ball = require("ball")
local touch = require("touch")
local B = data("balance")
local P, K = B.pitch, B.keeper
local M = {}

-- He has it in his arms, looks around and throws it to whoever stands free
local function holds(k, dt)
    local e = k.e
    e.vel = v3()
    turn(e, -90 * k.side, 360, dt)
    ball.pos, ball.vel = e.pos + dir_of(e.yaw) * 0.32 + UP * 1.02, v3()
    k.t += dt
    if k.t < K.hold then return end
    local best, most = nil, -1
    for _, q in men.mates(k) do
        local _, near = men.nearest(q.e.pos, function(o) return o.team ~= k.team end)
        if near > most then best, most = q, near end
    end
    e:overlay("arms", nil)
    e:play("shot", { fade = 0.06 })
    ball.pos = v3(ball.pos.x, 0.3, ball.pos.z)
    touch.pass_to(k, best)
    k.cool = 0.8
end
local function catch(k)
    local speed = vector.magnitude(ball.vel)
    k.seen = 0
    if speed > 17 and rand() < 0.6 then
        -- Too hard to hold: away to the side
        local z = if ball.pos.z < 0 then -1 else 1
        ball.vel = v3(k.side * rand(2, 5), rand(1, 3), z * rand(4, 7))
        k.cool = 0.4
        return touch.heard("save", speed)
    end
    touch.take(k)
    touch.heard("save", speed)
    k.t = 0
    k.e:overlay("arms", "holds", { fade = 0.12 })
end
-- Where he wants to stand, and how fast he goes there
local function place(k, dt)
    local e, line = k.e, k.home.x
    local out = flat(ball.pos) - v3(-k.side * P.long, 0, 0)
    local far = math.max(vector.magnitude(out), 0.1)
    local fast = ball.vel.x * -k.side
    k.seen = if fast > 7 and not touch.holder then (k.seen or 0) + dt else 0
    if k.seen > K.late then
        -- A shot: to where it will cross his line
        local secs = (ball.pos.x - line) * k.side / fast
        local z = ball.pos.z + ball.vel.z * secs
        if secs > 0 and math.abs(z) < P.goal + 0.5 then
            local off = z - e.pos.z
            if secs < 0.4 and math.abs(off) > K.reach * 0.8 and k.dive <= 0 then
                k.dive, k.off = 0.55, if off > 0 then 1 else -1
                e:play(if k.off * k.side > 0 then "dive_r" else "dive_l", { fade = 0.05 })
            end
            return v3(line, 0, z), K.speed
        end
    end
    -- A ball that nobody has close to the goal: get it. Somebody alone before him: make the angle small
    local _, near = men.nearest(ball.pos, function(q) return q ~= k end)
    local own = men.nearest(ball.pos, function(q) return q.team == k.team and not q.keeper end)
    if not touch.holder and far < 5 and near > dist(e.pos, ball.pos) then return flat(ball.pos), 5 end
    local step = K.out
    if touch.holder and touch.holder.team ~= k.team and far < 7 and dist(own.e.pos, ball.pos) > 2 then step = 2.6 end
    local at = v3(-k.side * P.long, 0, 0) + out / far * math.min(step, far * 0.6)
    return v3(at.x, 0, clamp(at.z, -P.goal, P.goal)), K.speed
end

function M.tick(k, dt)
    local e = k.e
    k.dive = math.max(0, (k.dive or 0) - dt)
    if touch.holder == k then return holds(k, dt) end
    if e.net.down > 0 then return end
    local reach = K.reach
    if k.dive > 0 then
        reach = K.dive
        e.vel = v3(0, 0, k.off * (if k.dive > 0.25 then 3.2 else 0))
        if k.dive < 0.05 then
            k.dive, e.net.down = 0, 0.55
        end
    else
        local to, speed = place(k, dt)
        local way = flat(to - e.pos)
        local d = vector.magnitude(way)
        e.vel = if d > 0.05 then way / d * math.min(speed, d * 8) else v3()
        turn(e, yaw_to(e.pos, ball.pos), 420, dt)
    end
    local h = touch.holder
    if k.cool > 0 or ball.goal or ball.pos.y > 2.1 or dist(e.pos, ball.pos) > reach then return end
    -- Out of the feet of an opponent too, but not from his own people
    if h and (h.team == k.team or dist(e.pos, ball.pos) > 0.6) then return end
    if h then h.cool = 0.5 end
    catch(k)
end

return M
