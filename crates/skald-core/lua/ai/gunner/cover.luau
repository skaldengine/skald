-- Deckung eines Testspielers: hinter eine Kiste, eine Mauer, ein Auto oder einen Türrahmen, dort ducken oder zurück-
-- treten, kurz heraus, schießen, wieder hinein. Wo Deckung ist, weiß `nav:cover`.
-- `b.post` ist sein Platz: { pos, dir, low, left, right, till, up, turn, out }
local arms = require("skald/arms")
local shooter = require("skald/shooter")
local legs = require("skald/ai/gunner/legs")
local C = {}

local LONG = 9 -- Sekunden, danach sucht er sich etwas anderes
local FAR = 9 -- näher am Gegner lohnt es sich nicht mehr

-- Vor wem er sich verstecken muss: sein Gegner und wen er sonst noch sieht
local function against(b)
    local out = { b.foe.e.pos }
    for _, k in b.e:known() do
        local t = shooter.of(k.who)
        if #out < 3 and k.seen and t and t ~= b.foe and not t:dead() and (t.team == "" or t.team ~= b.s.team) then
            table.insert(out, k.pos)
        end
    end
    return out
end
-- Wo schon ein anderer aus der Mannschaft steht oder hinwill
local function taken(b)
    local out = {}
    for _, s in shooter.list do
        local p = s.bot and s.bot.post
        if s ~= b.s and p and s.team ~= "" and s.team == b.s.team then table.insert(out, p.pos) end
    end
    return out
end
-- Ein Platz im Umkreis, nil: keiner. `shoot`: Von dort aus will er auch kämpfen
function C.find(b, radius, shoot)
    if not nav.ready or not b.foe then return nil end
    return nav:cover({
        from = b.e.pos, against = against(b), radius = radius, apart = taken(b), near = 5, shoot = shoot,
    })[1]
end
function C.leave(b) b.post = nil end

local function set(b, p, secs)
    p.till, p.up, p.turn = time.now + secs, false, 0
    p.side = if p.low then 0 elseif p.left and (not p.right or rand() < 0.5) then -1 else 1
    b.post = p
    legs.go(b, p.pos, { near = 0.35 })
end
-- Nur weg aus der Sicht
function C.hide(b)
    if time.now - (b.hid or -9) < 3 then return false end
    b.hid = time.now
    local p = C.find(b, 14, false)
    if p then set(b, p, LONG) end
    return p ~= nil
end

-- Lohnt es sich gerade, aus einer Deckung heraus zu kämpfen?
function C.take(b, w, d)
    if (b.look_cover or 0) > time.now or d < FAR or b.bolts or b.s.carries then return false end
    b.look_cover = time.now + rand(2.5, 5)
    if not w or w.kind ~= "ray" or w.pellets > 1 or rand() > b.l.cover then return false end
    local p = C.find(b, 8, true)
    if not p then return false end
    -- Wer etwas bewacht, bleibt dabei
    local g = b.goal
    if g and dist(g.pos, b.e.pos) < (g.radius or 1.2) + 2 and dist(g.pos, p.pos) > (g.radius or 1.2) + 2 then
        return false
    end
    set(b, p, rand(0.6, 1) * LONG)
    return true
end
-- Gilt der Platz noch? Er taugt nichts mehr, wenn der Gegner herumkommt
function C.holds(b)
    local p, k = b.post, b.know
    if not p or not b.foe or p.till < time.now or b.bolts then return false end
    if not k or not k.seen and k.since > 4 then return false end
    local d = flat(k.pos - p.pos)
    local n = vector.magnitude(d)
    if n < 4 or vector.dot(d, p.dir) < 0.3 * n then return false end
    b.watch = k.pos + v3(0, 1.3, 0)
    return true
end

-- Hinein und heraus
local function peek(b, p, dt)
    p.turn -= dt
    local a = b.s.arms
    local hit = p.up and time.now - (b.hit or -9) < 0.2
    if hit and p.turn > 0.25 and rand() < b.l.care then p.turn = 0.25 end
    if p.up and a.reload > 0 then p.turn = 0 end
    if p.turn > 0 then return end
    if not p.up and a.reload > 0 then return end
    p.up = not p.up
    p.turn = if p.up then rand(1.3, 2.6) else rand(0.6, 1.5)
    if p.side ~= 0 then
        local aside = vector.cross(p.dir, UP) * (0.9 * p.side)
        legs.go(b, if p.up then p.pos + aside else p.pos, { near = 0.2, run = false })
    end
end
-- Jeden Schritt nach den Beinen
function C.step(b, c, dt)
    local p = b.post
    if not p then return end
    if b.mode ~= "cover" and b.mode ~= "hide" then
        b.post = nil
        return
    end
    if b.mode == "cover" and (p.up or legs.there(b)) then peek(b, p, dt) end
    if p.low and not p.up and dist(b.e.pos, p.pos) < 1 then
        c.crouch, c.run = true, false
        -- Von hier träfe er nur die Kiste
        if b.mode == "cover" and arms.now(b.s.arms) then c.fire = false end
    end
end

return C
