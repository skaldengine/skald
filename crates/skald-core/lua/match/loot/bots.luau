-- Testspieler und Beute: was einer gerade brauchen kann, wie weit er dafür geht, und wann er sich versorgt.
local arms = require("skald/arms")
local bag = require("skald/match/bag")
local ring = require("skald/match/ring")
-- far, near: wie weit sie gehen, ohne Schusswaffe und sonst, in Metern. pick: setzt `skald/match/loot`
local T = { far = 70, near = 26, pick = nil }

local function guns(p)
    local n = 0
    for _, name in p.s.arms.list do
        if bag.gun(name) then n += 1 end
    end
    return n
end
local function plate(g, p) return p.s.s.armour / math.max(g.cfg.bag.armour, 1) end
-- Wie sehr er es will, in Metern Umweg. 0 = gar nicht
local function value(g, p, x)
    local d, a = g.cfg.items[x.name], p.s.arms
    if d.kind == "weapon" then
        if table.find(a.list, d.weapon) then return 0 end
        if guns(p) == 0 then return 100 end
        local mine = bag.found(p)
        if #mine < g.cfg.bag.places then return 24 end
        local worst
        for _, i in mine do
            for _, y in g.cfg.items do
                if y.weapon == a.list[i] and (not worst or y.worth < worst) then worst = y.worth end
            end
        end
        return if worst and d.worth > worst * 1.25 then 18 else 0
    end
    if bag.takes(g, p, x.name, x.n, false) == 0 then return 0 end
    if d.kind == "ammo" then
        for i, name in a.list do
            if table.find(d.fits, name) and a.stock[i] < arms.load(name).magazine * 2 then return 45 end
        end
        return 10
    end
    if d.kind == "room" then return 20 end
    local need = if d.kind == "heal" then 1 - p.s.f.hp / p.s.f.max_hp else 1 - plate(g, p)
    return (if bag.count(p, x.name) < 2 then 16 else 6) + need * 30
end
local function choose(g, p)
    local best, score
    local pos, r = p.e.pos, if guns(p) == 0 then T.far else T.near
    for _, x in g.lies do
        local far = dist(x.pos, pos)
        if far > r or x.shy == p.key or x.vain and x.vain[p.key] or ring.past(g, x.pos) then continue end
        -- Einer von den eigenen Leuten ist schon unterwegs dahin
        local q = x.by
        if q and q ~= p and q.want == x and q.alive and g:side(q) == g:side(p) then continue end
        local n = value(g, p, x) - far - math.abs(x.pos.y - pos.y) * 2
        if n > 0 and (not score or n > score) then
            best, score = x, n
        end
    end
    if best then best.by = p end
    return best
end
-- Ziel eines Testspielers, nil = er braucht nichts von hier
function T.goal(g, p)
    if not p.bag or p.s.carries or g.s.phase ~= "live" and g.s.phase ~= "warmup" then return nil end
    if time.now > (p.browse or 0) or p.want and p.want.over then
        local was = p.want
        p.browse, p.want = time.now + rand(1, 1.8), choose(g, p)
        if p.want ~= was then p.wished = time.now end
    end
    local x = p.want
    if not x then return nil end
    -- Er kommt nicht hin: Dieses lässt er künftig liegen
    if time.now - p.wished > 25 then
        x.vain = x.vain or {}
        x.vain[p.key], p.want, p.browse = true, nil, 0
        return nil
    end
    -- Tauschen geht nur mit der Taste
    if dist(x.pos, p.e.pos) < 1.2 then
        local n = bag.takes(g, p, x.name, x.n, true)
        local i = table.find(g.lies, x)
        if i and n > 0 then T.pick(g, p, i, n) end
        p.want, p.browse = nil, 0
        return nil
    end
    -- Ohne Schusswaffe läuft er vor jedem davon, bis er eine hat
    return { pos = x.pos, radius = 0.7, run = guns(p) == 0, why = `fetches {g.cfg.items[x.name].title}` }
end
-- In Ruhe heilt er sich und legt Rüstung an
function T.care(g, p)
    local b = p.bot
    if b.sees or b.calm < 2 or p.s.busy then return end
    for _, name in g.cfg.uses do
        local d = g.cfg.items[name]
        local low = if d.kind == "heal" then p.s.f.hp / p.s.f.max_hp else plate(g, p)
        if low < 0.65 and bag.use(g, p, name) then return end
    end
end

return T
