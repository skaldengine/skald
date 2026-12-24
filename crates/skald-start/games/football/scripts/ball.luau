-- How the ball flies, rolls and bounces. Only numbers: it asks neither the world nor the players, so that a pass can be
-- worked out beforehand. A loose body of the engine would do as well, but nobody could aim it to the centimetre.
local B = data("balance")
local P, b = B.pitch, B.ball
local R, POST = b.radius, 0.06
local GRAVITY = 9.81
local M = { pos = v3(0, R, 0), vel = v3(), goal = nil }

-- Put it down
function M.put(pos)
    M.pos, M.vel, M.goal = v3(pos.x, R, pos.z), v3(), nil
end
-- Off something with this normal. Returns how hard it was, m/s
local function bounce(n, left)
    local into = vector.dot(M.vel, n)
    if into >= 0 then return 0 end
    M.vel -= n * into * (1 + left)
    return -into
end
-- Two posts and the bar of the goal on this side, -1 or 1
local function frame(s, heard)
    local p = M.pos
    for _, z in { -P.goal, P.goal } do
        local to = v3(p.x - s * P.long, 0, p.z - z)
        local d = vector.magnitude(to)
        if p.y < P.high + POST and d < R + POST and d > 0 then
            local n = to / d
            M.pos += n * (R + POST - d)
            local hard = bounce(n, b.post)
            if hard > 1 then heard("post", hard) end
        end
    end
    local to = v3(p.x - s * P.long, p.y - P.high, 0)
    local d = vector.magnitude(to)
    if math.abs(p.z) < P.goal and d < R + POST and d > 0 then
        local n = to / d
        M.pos += n * (R + POST - d)
        local hard = bounce(n, b.post)
        if hard > 1 then heard("post", hard) end
    end
end
-- Behind the line, between the posts: the net holds it
local function caught(s, heard)
    local p, v = M.pos, M.vel
    if not M.goal then
        M.goal = s
        heard("net", vector.magnitude(v))
    end
    local deep = s * p.x - P.long
    local x = if deep > P.deep - R then s * (P.long + P.deep - R) else p.x
    local z = clamp(p.z, R - P.goal, P.goal - R)
    local y = math.min(p.y, P.high - R)
    if x ~= p.x or z ~= p.z or y ~= p.y then
        M.pos = v3(x, y, z)
        M.vel = v3(v.x * 0.1, v.y * 0.5, v.z * 0.2)
    end
end
local function step(h, heard)
    local v = M.vel
    if M.pos.y > R + 0.001 or v.y > 0 then
        v = v * (1 - b.air * h) - UP * GRAVITY * h
    else
        local fast = vector.magnitude(v)
        v = if fast > 0 then v * math.max(0, 1 - b.roll * h / fast) else v
    end
    M.vel = v
    M.pos += v * h
    if M.pos.y < R then
        local hard = -v.y
        M.pos = v3(M.pos.x, R, M.pos.z)
        -- A small hop ends, or it would tremble for ever
        M.vel = v3(v.x, if hard > 0.7 then hard * b.bounce else 0, v.z)
        if hard > 2.5 then heard("ball", hard * 0.4) end
    end
    local s = if M.pos.x < 0 then -1 else 1
    if M.goal then return caught(M.goal, heard) end
    frame(s, heard)
    local p = M.pos
    local deep = s * p.x - P.long
    if math.abs(p.z) < P.goal and p.y < P.high then
        if deep > R then caught(s, heard) end
    elseif deep > -R then
        M.pos = v3(s * (P.long - R), p.y, p.z)
        local hard = bounce(v3(-s, 0, 0), b.board)
        if hard > 1 then heard("board", hard) end
    end
    p = M.pos
    if math.abs(p.z) > P.wide - R then
        local t = if p.z < 0 then -1 else 1
        M.pos = v3(p.x, p.y, t * (P.wide - R))
        local hard = bounce(v3(0, 0, -t), b.board)
        if hard > 1 then heard("board", hard) end
    end
end
-- `heard(what, speed)` for everything it meets. In small pieces, so that a hard shot cannot jump over a post
function M.step(dt, heard)
    local n = math.max(1, math.ceil(vector.magnitude(M.vel) * dt / (R * 0.8)))
    for _ = 1, n do
        step(dt / n, heard)
    end
end
-- Kick it from where it is, so that it comes past `to` with this speed. `lift`: how high it is there
function M.kick(to, speed, lift)
    local way = flat(to - M.pos)
    local d = math.max(vector.magnitude(way), 0.1)
    local secs = d / speed
    M.vel = way / d * speed
    if lift then M.vel += UP * ((lift - M.pos.y) / secs + GRAVITY * secs / 2) end
end
-- Where it will be in so many seconds if nobody touches it
function M.ahead(secs)
    local v = flat(M.vel)
    local fast = vector.magnitude(v)
    if fast < 0.1 then return M.pos end
    local t = if M.pos.y > R + 0.05 then secs else math.min(secs, fast / b.roll)
    local p = M.pos + v / fast * (fast * t - (if M.pos.y > R + 0.05 then 0 else b.roll * t * t / 2))
    return v3(clamp(p.x, -P.long, P.long), R, clamp(p.z, -P.wide, P.wide))
end

return M
