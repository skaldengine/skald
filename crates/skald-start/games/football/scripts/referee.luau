-- The match: kick-off, clock, goals, the end, and who plays whom. Only the program that decides runs this.
local net = require("skald/net")
local men = require("men")
local mind = require("mind")
local ball = require("ball")
local touch = require("touch")
local keeper = require("keeper")
local B = data("balance")
local M = { versus = false } -- versus: people play against each other. Otherwise all of them are blue
local S = net.state
local left, t, next_ = B.match.secs, 0, "blue"

-- ---------------- Who plays whom
local function people(team)
    local n = 0
    for _, m in men.list do
        if m.team == team and m.who then n += 1 end
    end
    return n
end
-- A man for this person: of the team that they want, or of the one that has fewer people
function M.seat(p, team)
    local blue, red = people("blue"), people("red")
    team = team or (if M.versus and red < blue then "red" else "blue")
    if people(team) >= 3 then team = if team == "blue" then "red" else "blue" end
    local m = men.nearest(ball.pos, function(q) return q.team == team and not q.keeper and not q.who end)
    if not m then return end
    for _, q in men.list do
        if q.who == p then q.who = nil end
    end
    p.figure, m.who = m.e, p
end
function M.man_of(p)
    for _, m in men.list do
        if m.who == p then return m end
    end
    return nil
end
-- The man stays, the computer goes on with him
function M.leave(p)
    p.figure = nil
    for _, m in men.list do
        if m.who == p then m.who = nil end
    end
end
function M.other_side(p)
    local m = M.man_of(p)
    if m then M.seat(p, if m.team == "blue" then "red" else "blue") end
end

-- ---------------- The match
local function line_up(team)
    touch.take(nil)
    ball.put(v3())
    local first = nil
    for _, m in men.list do
        local e, f = m.e, m.e.net
        f.wind, f.slide, f.down = 0, 0, 0
        m.cool, m.waits, m.order, m.draw, m.give, m.dive = 0, 0, nil, nil, nil, 0
        local pos = m.home
        if m.team == team and m.n == 2 then
            pos, first = v3(-m.side * 0.55, 0, 0), m
        end
        e:overlay("arms", nil)
        e:stop(0.1)
        e:teleport(pos, -90 * m.side)
        e.vel = v3()
    end
    touch.take(first)
end
local function phase(name)
    S.phase, t = name, 0
end
local function kickoff(team)
    line_up(team)
    phase("kickoff")
end
-- A new match with everybody who is there
function M.begin()
    left = B.match.secs
    S.blue, S.red, S.left, S.golden = 0, 0, left, false
    for _, p in net.players do
        if not M.man_of(p) then M.seat(p) end
    end
    next_ = if rand() < 0.5 then "blue" else "red"
    kickoff(next_)
end
-- Somebody wants another match. Not at once: they may still be pressing the key for the last pass
function M.again()
    if S.phase == "over" and t > 1.5 then M.begin() end
end
-- Behind the title the computer plays on its own
function M.warm_up()
    line_up("blue")
    phase("title")
end
local function mood(clip_of)
    for _, m in men.list do
        m.e:overlay("arms", clip_of(m), { fade = 0.2 })
    end
end
local function goal()
    local team = if ball.goal > 0 then "blue" else "red"
    next_ = if team == "blue" then "red" else "blue"
    S[team] += 1
    mood(function(m) return if m.team == team then "cheer" else "gutted" end)
    phase("goal")
end
local function over()
    touch.take(nil)
    touch.heard("whistle", 22)
    mood(function(m)
        local mine, theirs = if m.team == "blue" then S.blue else S.red, if m.team == "blue" then S.red else S.blue
        return if mine > theirs then "cheer" else "gutted"
    end)
    phase("over")
end

-- What the computer does with its men, and what the ball does
local function play(dt)
    for _, m in men.list do
        if m.keeper then
            m.e.net.down = math.max(0, m.e.net.down - dt)
            keeper.tick(m, dt)
        elseif not m.who then
            men.walk(m, mind.think(m, touch.holder, dt), dt)
        end
    end
    touch.tick(dt)
end
function M.tick(dt)
    t += dt
    local now = S.phase
    if now == "kickoff" then
        for _, m in men.list do
            m.e.vel = v3()
        end
        touch.tick(dt)
        if t > B.match.kickoff then
            touch.heard("whistle", 12)
            phase("play")
        end
    elseif now == "play" then
        play(dt)
        left = math.max(0, left - dt)
        S.left = left
        if ball.goal then return goal() end
        if left > 0 then return end
        if S.blue ~= S.red then return over() end
        S.golden = true
    elseif now == "title" then
        play(dt)
        if not ball.goal then
            t = 0
        elseif t > 2.5 then
            M.warm_up()
        end
    elseif now == "goal" then
        play(dt)
        if t < B.match.cheer then return end
        if S.golden then over() else kickoff(next_) end
    else
        for _, m in men.list do
            if m.keeper or not m.who then m.e.vel = v3() end
        end
        ball.step(dt, touch.heard)
    end
end

return M
