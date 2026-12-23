-- Mitspieler ohne Mensch: Der Server lenkt sie mit derselben Funktion wie alle, nur denkt er sich die Eingabe aus
local net = require("skald/net")
local gehen = require("netz/gehen")
local M = { FULL = 4 }
local NAMES = { "Ulf", "Tilda", "Grim", "Maris" }
local mind = {}

-- So viele, dass auch wenige Menschen genug Gegner haben. Wer dazukommt, löst einen ab
local function fill()
    local people, bots = 0, {}
    for _, p in net.players do
        if p.bot then
            table.insert(bots, p)
        else
            people += 1
        end
    end
    local want = math.max(0, M.FULL - people)
    if #bots < want then
        net.add_bot(NAMES[#bots + 1])
    elseif #bots > want then
        net.kick(bots[#bots])
    end
end

-- Neigung der Kamera, bei der ein Fass in der Schale landet: die steilere der beiden Bahnen
local function pitch(from, to)
    local d, h, v2 = dist(flat(from), flat(to)), to.y - from.y, gehen.SPEED ^ 2
    local root = v2 * v2 - 9.81 * (9.81 * d * d + 2 * h * v2)
    if root < 0 then return nil end
    local up = math.deg(math.atan((v2 + math.sqrt(root)) / (9.81 * d)))
    return (up - 58) / 1.1
end

local function think(p, e, goal, dt)
    local m = mind[p]
    if not m or m.e ~= e then
        m = { e = e, wait = rand(0.6, 2), at = e.pos, miss = 0 }
        mind[p] = m
    end
    local side = if e.net.team == "blue" then -1 else 1
    m.wait -= dt
    if dist(flat(e.pos), flat(m.at)) < 0.5 or m.wait < -2 then
        m.at = v3(side * rand(4.2, 8.5), 0, rand(-7, 7))
        if m.wait < -2 then m.wait = rand(0.8, 1.6) end
    end
    local to = flat(m.at - e.pos)
    local far = vector.magnitude(to)
    local throws = m.wait <= 0 and e.net.cooldown == 0
    local yaw = yaw_to(e.pos, goal) + (if throws then rand(-3, 3) else 0)
    local up = pitch(gehen.hand(e), goal)
    if throws then m.wait = rand(1.4, 3.4) end
    throws = throws and up ~= nil
    local r = math.rad((up or 0) + rand(-1.5, 1.5))
    local ahead = dir_of(yaw)
    local go_ = if far > 0.3 and m.wait > 0.3 then to / far else v3()
    return {
        yaw = yaw % 360,
        dir = ahead * math.cos(r) + UP * math.sin(r),
        x = vector.dot(go_, vector.cross(ahead, UP)),
        y = vector.dot(go_, ahead),
        pressed = function(_, name) return name == "attack" and throws end,
        down = function(_, name) return name == "sprint" and far > 5 end,
    }
end

function M.tick(dt, goals, throw)
    fill()
    for _, p in net.players do
        local e = p.figure
        if p.bot and e then
            gehen.walk(e, think(p, e, goals[if e.net.team == "blue" then "green" else "blue"], dt), dt, throw)
        end
    end
end

return M
