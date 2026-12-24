-- Was ein Schuss anrichtet: Strahlen, Geschosse, Klingen, Explosionen. Zeigen tut es `show`.
local arms = require("skald/arms")
local shell = require("skald/arms/shell")
local blast = require("skald/arms/blast")
local ride = require("skald/shooter/ride")
local F = {}
local shooter, show

function F.setup(m)
    shooter = m
    show = require("skald/shooter/show")
end

-- Treffer eines Strahls auf Figuren. `sum` fasst die Kugeln einer Ladung zusammen
local function wound(s, w, h, dir, sum)
    local t = shooter.of(h.entity)
    if not t then
        if not shooter.decides then return end
        emit("struck", { s = s, e = h.entity, weapon = w.name, pos = h.pos, dir = dir, damage = w.damage * h.left })
        return
    end
    local n = w.damage * arms.fall(w, h.dist) * (w.zones[h.zone] or w.zones.body or 1) * h.left
    local k = sum[t]
    if not k then
        k = { n = 0, zone = h.zone, pos = h.pos, dir = dir, dist = h.dist, best = 0 }
        sum[t] = k
        table.insert(sum, t)
    end
    k.n += n
    if n > k.best then
        k.best, k.zone, k.pos = n, h.zone, h.pos
    end
end
local function settle(s, w, sum)
    for _, t in ipairs(sum) do
        local k = sum[t]
        t:hurt(k.n, {
            by = s, zone = k.zone, pos = k.pos, dir = k.dir, dist = k.dist, weapon = w.name, armour = w.armour,
            push = w.push,
        })
    end
end
-- Was ein Treffer an Dingen tut: Zerbrechliches bricht, Loses fliegt. `n`: Stoß in Ns. Über eine Leitung rechnet das
-- jeder selbst, denn überall fliegen dieselben Kugeln
local function knock(h, dir, n)
    local e = h.entity
    if not e or h.zone or n <= 0 then return end
    if shooter.later then
        table.insert(shooter.later, function() knock(h, dir, n) end)
        return
    end
    if not e.alive then return end
    local used = e:smash(h.pos, dir * n, nil, 400)
    if used < 1 and e.alive and e.mass > 0 then e:kick(dir * (n * (1 - used)), h.pos) end
end
-- Ein Fahrzeug nimmt Schaden, und dahinter kann noch jemand sitzen. Alles andere wird nur angestoßen
local function strike(s, w, h, dir, n, sum)
    local r = ride.of(h.entity)
    if not r then
        knock(h, dir, n)
        return
    end
    local x = ride.struck(r, s, h, dir, w.damage * arms.fall(w, h.dist) * h.left, w.name)
    if x then wound(s, w, x, dir, sum) end
end
local function ray(s, w, ev, from)
    local all, sum = {}, {}
    for i, dir in ev.dirs do
        local hits = world:shoot({
            from = from, dir = dir, range = w.range, by = s.e, pierce = w.pierce, bodies = w.bodies,
            skip = ride.skip(s),
        })
        all[i] = hits
        for _, h in hits do
            if h.zone then wound(s, w, h, dir, sum) else strike(s, w, h, dir, w.force * h.left, sum) end
        end
    end
    settle(s, w, sum)
    return all
end

-- Explosion einer Waffe oder Fähigkeit: b = { radius, damage, edge, push, own }
function F.blast(pos, b, by, weapon)
    show.blast(pos, b)
    local who = {}
    for _, t in shooter.list do
        if not t:dead() then table.insert(who, t.e) end
    end
    blast.at(pos, b, who, function(e, k, dir, d)
        -- Ein Treffer davor kann ihn entfernt haben
        local t = shooter.of(e)
        if not t then return end
        local n = b.damage * k
        if t == by then n *= b.own or 0.5 end
        t:hurt(n, { by = by, pos = e.pos + v3(0, 1, 0), dir = dir, dist = d, weapon = weapon, armour = 0.5 })
        if not t:dead() then
            require("skald/shooter/walk").push(t, (dir + v3(0, 0.35, 0)) * ((b.push or 6) * k))
        end
    end)
    ride.blast(pos, b, by, weapon)
    local power = if (b.power or -1) < 0 then b.damage * 6 else b.power
    if power > 0 then
        world:blast({ pos = pos, radius = b.radius, power = power, figures = false, crater = b.crater })
    end
    emit("blast", { pos = pos, by = by, weapon = weapon, radius = b.radius })
end
local function throw(s, w, ev, from)
    for _, dir in ev.dirs do
        shell.throw({
            from = from + dir * 0.35,
            dir = dir,
            desc = w.shot,
            by = s.e,
            skip = ride.skip(s),
            touch = function(x, h, speed)
                if h.zone and not w.shot.blast then
                    local sum = {}
                    wound(s, w, h, dir, sum)
                    settle(s, w, sum)
                elseif speed and speed > 1 then
                    show.bounce(x, h, speed)
                end
            end,
            over = function(x, h)
                if w.shot.blast then F.blast(x.pos + (if h then h.normal * 0.08 else v3()), w.shot.blast, s, w.name) end
                if w.shot.effect then
                    local ability = shooter.ability
                    ability.run({ w.shot.effect }, s.u, { pos = x.pos, dir = dir, name = w.name })
                end
                if h and not w.shot.blast then
                    local sum = {}
                    if not h.zone then strike(s, w, h, dir, w.force, sum) end
                    settle(s, w, sum)
                    show.land(s, w, dir, h)
                end
            end,
        })
    end
end
-- Klinge: ein Fächer kurzer Strahlen, jeder Gegner höchstens einmal
local function slash(s, w)
    local from, sum, wall = s:eye() - v3(0, 0.12, 0), {}, nil
    local n = 5
    for i = 1, n do
        local a = (i - (n + 1) / 2) / n * w.blade.arc
        local dir = shooter.ahead(s.s.yaw + a, s.s.pitch * (1 - math.abs(a) / 120))
        for _, h in world:shoot({ from = from, dir = dir, range = w.blade.reach, by = s.e, width = 0.18 }) do
            local t = h.zone and shooter.of(h.entity)
            if t and not sum[t] and t.team ~= s.team or t and s.team == "" and not sum[t] then
                wound(s, w, h, dir, sum)
                if vector.dot(dir_of(t.e.yaw), flat(dir)) > 0.6 then
                    sum[t].n *= w.blade.back
                    sum[t].zone = "back"
                end
            elseif not h.zone and (not wall or h.dist < wall.dist) then
                wall = h
                wall.dir = dir
            end
        end
    end
    if wall then strike(s, w, wall, wall.dir, w.force * 4, sum) end
    settle(s, w, sum)
    show.slash(s, w, #sum > 0, wall)
end

function F.shot(s, ev)
    local w = ev.weapon
    local from = s:eye()
    if w.kind == "blade" then
        s.s.strike = w.blade.at
        ev.hits = {}
    elseif w.kind == "ray" then
        ev.hits = ray(s, w, ev, from)
    else
        throw(s, w, ev, from)
        ev.hits = {}
    end
    ev.from = from
    show.fire(s, ev)
    if s.e.alive and w.noise > 0 and nav.ready then
        nav:noise(from, w.noise, s.e, { kind = "shot" })
    end
    emit("fire", {
        s = s, weapon = w.name, from = from, dirs = ev.dirs, hits = ev.hits, n = ev.n,
        ahead = ev.ahead, spread = ev.spread,
    })
end
function F.step(s, dt)
    if s.s.strike > 0 then
        s.s.strike -= dt
        if s.s.strike <= 0 then
            local w = arms.now(s.arms)
            if w and w.kind == "blade" then slash(s, w) end
        end
    end
end

return F
