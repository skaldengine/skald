-- What the computer thinks: for everybody on the field whom no person plays. The result is the same as what a person
-- presses, a table for `men.walk`. It knows no more than one sees from the stand.
local men = require("men")
local ball = require("ball")
local B = data("balance")
local P = B.pitch
local M = { level = B.level.normal }

-- How close an opponent stands to the line from a to b, metres
local function lane(m, a, b)
    local way = flat(b - a)
    local long = math.max(vector.magnitude(way), 0.1)
    local dir, free = way / long, 9
    for _, q in men.list do
        if q.team == m.team or q.keeper then continue end
        local to = flat(q.e.pos - a)
        local along = vector.dot(to, dir)
        if along > 0 and along < long then free = math.min(free, vector.magnitude(to - dir * along)) end
    end
    return free
end
-- The mate who is easiest to reach and brings the ball forward
local function open(m)
    local best, most = nil, 0.35
    for _, q in men.mates(m) do
        local d = dist(q.e.pos, m.e.pos)
        if d < 3 or d > B.pass.far then continue end
        local ahead = (q.e.pos.x - m.e.pos.x) * m.side
        local worth = math.min(lane(m, m.e.pos, q.e.pos), 3) / 3 + ahead * 0.05 - math.abs(d - 9) * 0.02
        if worth > most then
            best, most = q, worth
        end
    end
    return best
end
local function toward(m, spot, c)
    local way = flat(spot - m.e.pos)
    local d = vector.magnitude(way)
    if d < 0.35 then return end
    way = way / d * math.min(1, d / 1.2)
    c.x, c.y, c.sprint = way.x, -way.z, d > 2.5
end

local function decide(m, d, near)
    local L = M.level
    local pos, goal = m.e.pos, v3(m.side * P.long, 0, 0)
    local free = lane(m, pos, goal)
    local likely = if d < 5 then 0.9 elseif d < 8.5 then 0.6 elseif d < 12.5 then 0.25 else 0
    if free > 0.5 and rand() < likely then
        -- Into the corner that the keeper leaves open
        local keeper = men.nearest(goal, function(q) return q.keeper end)
        local corner = if keeper.e.pos.z > 0 then -1 else 1
        m.aim = corner * rand(1.1, 1.75) + rand(-L.miss, L.miss)
        m.draw = clamp(0.2 + d * 0.035 + rand(-0.1, 0.15), 0.1, 0.75)
        return
    end
    local mate = open(m)
    if mate and (near < 2 and rand() < 0.6 or rand() < 0.07) then m.give = mate end
end
-- With the ball: to the goal, around whoever stands in the way
local function carry(m, c)
    local pos, goal = m.e.pos, v3(m.side * (P.long - 1), 0, 0)
    local d = dist(pos, goal)
    local ahead = vector.normalize(flat(goal - pos))
    local way, near = ahead, 9
    for _, q in men.list do
        if q.team == m.team or q.keeper then continue end
        local off = flat(pos - q.e.pos)
        local far = math.max(vector.magnitude(off), 0.2)
        if far > 4 or vector.dot(off, ahead) > 0.6 then continue end
        near = math.min(near, far)
        -- Aside, on the side on which one is already
        local side = vector.cross(ahead, UP)
        way += side * (if vector.dot(off, side) >= 0 then 1 else -1) * (4 - far) * 0.42
    end
    -- Away from the boards
    if math.abs(pos.z) > P.wide - 1.5 then way += v3(0, 0, -pos.z / P.wide) end
    if m.draw then
        c.shoot = m.e.net.wind < m.draw
        if not c.shoot then m.draw = nil end
        way = goal - pos
    elseif m.now then
        decide(m, d, near)
        if m.draw then c.shoot = true end
        if m.give then c.pass = true end
    end
    way = vector.normalize(flat(way))
    c.x, c.y, c.sprint = way.x, -way.z, near > 3 or near < 1.4
end
-- Own people have it: come free, one behind the ball and two in front
local function support(m, c)
    local at = ball.pos.x * m.side + (if m.n == 1 then -6 else 5)
    local spot = v3(m.side * clamp(at, 4 - P.long, P.long - 3.5), 0, m.home.z + ball.pos.z * 0.15)
    -- Not into the shadow of an opponent
    if lane(m, ball.pos, spot) < 1 then spot += v3(0, 0, if spot.z > ball.pos.z then 2 else -2) end
    toward(m, v3(spot.x, 0, clamp(spot.z, 1 - P.wide, P.wide - 1)), c)
end
local function defend(m, holder, c)
    local rank = 0 -- how many of the own team are closer to the ball, persons left out
    local mine = dist(m.e.pos, ball.pos)
    for _, q in men.mates(m) do
        if not q.who and dist(q.e.pos, ball.pos) < mine then rank += 1 end
    end
    if rank == 0 then
        -- Between ball and goal, then at the ball itself
        local spot = ball.ahead(clamp(mine / 7, 0.05, 0.7))
        if holder and mine > 1.6 then spot -= v3(m.side * 0.7, 0, 0) end
        toward(m, spot, c)
        c.sprint = mine > 1.2
        if m.now and holder and mine < 1.7 and mine > 0.9 and rand() < M.level.tackle then
            toward(m, ball.pos, c)
            c.tap = true
        end
        return
    end
    -- The others close the way to the own goal, each on his side
    local deep = if rank == 1 then 0.55 else 0.72
    local spot = lerp(ball.pos, v3(-m.side * P.long, 0, 0), deep)
    toward(m, spot + v3(0, 0, clamp(m.home.z * 0.45, -3, 3)), c)
end

-- holder: who has the ball, or nil
function M.think(m, holder, dt)
    local c = { x = 0, y = 0, pace = M.level.speed }
    m.left = (m.left or 0) - dt
    m.now = m.left <= 0 -- decide something in this frame
    if m.now then m.left = M.level.think * rand(0.8, 1.2) end
    if holder ~= m then m.draw, m.give = nil, nil end
    if m.waits and m.waits > 0 then
        m.waits = if holder then 0 else m.waits - dt
        toward(m, ball.ahead(clamp(dist(m.e.pos, ball.pos) / 12, 0.05, 0.6)), c)
        c.sprint = true
    elseif holder == m then
        carry(m, c)
    elseif holder and holder.team == m.team then
        support(m, c)
    else
        defend(m, holder, c)
    end
    return c
end

return M
