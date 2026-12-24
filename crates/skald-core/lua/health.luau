-- Leben für alles, was getroffen werden kann. Der Stand liegt im Bauteil `health` des Dings.
--   local health = require("skald/health")
--   health.hurt(e, 25, { by = me, pos = hit.pos, dir = dir, kind = "bullet" })
local P = require("skald/parts")
local who = require("skald/who")
local H = {}
local before = {}

function H.of(e) return P.of(e, "health") end
-- f(hit) darf hit.amount ändern, bevor es zählt. hit: who, by, amount, pos, dir, kind
function H.before(f) table.insert(before, f) end

local function middle(e) return e.pos + UP * e.height * 0.6 end
local function team_of(by)
    local h = by and H.of(by)
    return if h then h.team else ""
end
local function shove(e, dir, push)
    if push == 0 then return end
    local p = who.of(e)
    if p and p.move then
        p.move:push(flat(dir) * push, push * 0.35)
    elseif e.height > 0 then
        e.jump = push * 0.3
    else
        e:push(dir * push)
    end
end
local function die(h, hit)
    h.hp, h.dead, h.since = 0, true, 0
    local p = who.of(h.e)
    if p then p.dead = true end
    emit("died", hit)
end

-- Gibt zurück, was durchkam. o.over: Gift und Feuer, ohne Zucken und ohne die Schonzeit danach
function H.hurt(e, amount, o)
    o = o or {}
    if not e or not e.alive then return 0 end
    local s = P.of(e, "switch")
    if s then s:shot(o.by) end
    if not e.alive then return 0 end
    local pos, dir = o.pos or middle(e), o.dir or v3()
    -- Kämpfer haben eigene Regeln: ausweichen, Haltung, Treffergefühl
    local fighter = who.combat and who.combat.of(e)
    if fighter then
        local was = fighter.hp
        local by = o.by and who.combat.of(o.by)
        who.combat.damage(fighter, by, { damage = amount, knock = o.push and o.push / 4, stop = o.stop }, pos, dir)
        return was - fighter.hp
    end
    local h = H.of(e)
    if not h or h.dead or h.immune > 0 and not o.over then return 0 end
    if o.by and o.by ~= e and h.team ~= "" and team_of(o.by) == h.team then return 0 end
    local hit = { who = e, by = o.by, amount = amount, pos = pos, dir = dir, kind = o.kind or "" }
    for _, f in before do
        f(hit)
    end
    if hit.amount <= 0 then return 0 end
    local rest = hit.amount
    local held = math.min(h.shield, rest)
    h.shield -= held
    h.hp = math.max(h.hp - (rest - held), 0)
    h.quiet = 0
    if not o.over then
        h.immune = h.o.safe
        if e.height > 0 then e:flinch(dir * 1.5, pos) end
    end
    shove(e, dir, o.push or 0)
    emit("hurt", hit)
    if h.hp <= 0 then die(h, hit) end
    return hit.amount
end
function H.kill(e, by, kind)
    if not e or not e.alive then return end
    local h = H.of(e)
    if h and h.dead then return end
    if h then
        die(h, { who = e, by = by, amount = h.hp, pos = e.pos, dir = v3(), kind = kind or "" })
        return
    end
    -- Auch ohne Leben kann man abstürzen
    local p = who.of(e)
    if p and p.dead then return end
    if p then p.dead = true end
    emit("died", { who = e, by = by, amount = 0, pos = e.pos, dir = v3(), kind = kind or "" })
end
function H.heal(e, amount)
    local h = H.of(e)
    if not h or h.dead then return 0 end
    local n = math.min(amount, h.max - h.hp)
    if n > 0 then
        h.hp += n
        emit("healed", { who = e, amount = n })
    end
    return n
end
-- Wieder ganz, auch nach dem Tod
function H.reset(e)
    local h, p = H.of(e), who.of(e)
    if p then p.dead = false end
    if h then h.hp, h.shield, h.dead, h.immune, h.quiet = h.max, h.o.shield, false, 0, 0 end
end
-- Was eine Explosion erreichen kann: Figuren, lose Körper und alles Feste, das zählt, wie Fässer und Zielscheiben
local function around(pos, radius)
    local list = world:near(pos, radius)
    for _, kind in { "health", "switch" } do
        for _, p in P.all(kind) do
            local e = p.e
            if e.alive and vector.magnitude(e.pos - pos) <= radius and not table.find(list, e) then
                table.insert(list, e)
            end
        end
    end
    return list
end
-- Explosion: in der Mitte voll, am Rand nichts. Was hinter einer Wand steht, bleibt heil
function H.near(pos, radius, amount, o)
    o = o or {}
    local list = {}
    for _, e in around(pos, radius) do
        -- Wer eben starb, kann andere mitgenommen haben
        if not e.alive then continue end
        local at = middle(e)
        local d = at - pos
        local far = vector.magnitude(d)
        if far > radius then continue end
        local dir = if far > 0.01 then d / far else UP
        local wall = far > 0.3 and world:ray(pos, dir, far - 0.2)
        if wall and wall.entity ~= e then continue end
        local k = 1 - far / radius
        local push = (o.push or 0) * k
        if H.of(e) or who.combat and who.combat.of(e) or P.of(e, "switch") then
            H.hurt(e, amount * k, { by = o.by, kind = o.kind or "blast", push = push, pos = at, dir = dir })
        elseif push > 0 then
            shove(e, vector.normalize(dir + UP * 0.4), push)
        end
        table.insert(list, e)
    end
    return list
end

return H
