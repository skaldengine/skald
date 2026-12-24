-- Kampfbaukasten: Leben, Haltung, Angriffe mit Zeitfenstern, Ausweichen, Kombos, Treffergefühl.
-- Zeitfenster stehen als Ereignisse in der Animation: "an" (Schaden an), "aus" (Schaden aus),
-- "frei" (ab hier darf die nächste Aktion beginnen), "drehen_aus" (Ziel nicht mehr verfolgen).
local M = { list = {} }
-- Kämpfer nach Ding, und für welche Liste das gilt: In einer Schlacht wird tausendmal je Sekunde gefragt
local by, known, count = {}, nil, -1
local F = {}
F.__index = F
require("skald/who").combat = M -- skald/health verletzt Kämpfer nach ihren eigenen Regeln

-- o: { hp, poise (Standfestigkeit), poise_regen, team }
function M.fighter(e, o)
    local f = setmetatable({
        e = e,
        hp = o.hp,
        max_hp = o.hp,
        poise = o.poise or 20,
        max_poise = o.poise or 20,
        poise_regen = o.poise_regen or 8,
        team = o.team or "",
        state = "frei",
        t = 0,
        invuln = 0,
        shown = o.hp,
        hits = {},
        free = true,
    }, F)
    -- Wen es nicht mehr gibt, der muss nicht mehr gefunden werden
    for i = #M.list, 1, -1 do
        if not M.list[i].e.alive then table.remove(M.list, i) end
    end
    -- Nur wenn seit dem letzten Mal niemand die Liste änderte, sonst zählt `of` neu
    local same = known == M.list and count == #M.list
    table.insert(M.list, f)
    if same then
        by[e] = by[e] or f
        count += 1
    else
        count = -1
    end
    return f
end

function M.of(e)
    if known ~= M.list or count ~= #M.list then
        by, known, count = {}, M.list, #M.list
        for _, f in M.list do
            by[f.e] = by[f.e] or f
        end
    end
    return if e == nil then nil else by[e]
end

function M.clear() M.list = {} end

-- Angriff: a = { clip=, damage=, poise=, speed=, stop=, shake=, turn=, swing= (Klang beim Schwung), pitch=, sound=
-- (Klang beim Treffer), knock=, bone= (Knochen statt Waffe, bei Tieren "jaw" oder "paw_l"), radius= }
-- Statt clip auch act = "slash": Dann sucht die Engine den Hieb aus, der bei `to` ankommt
function F:attack(a)
    self.state, self.act, self.free, self.queued, self.turning = "angriff", a, false, nil, a.turn or 0
    self.t = 0
    self.e.vel = v3()
    if a.act then
        self.e:act(a.act, { to = a.to, yaw = a.yaw, most = a.most, ["until"] = "an", fade = a.fade, speed = a.speed })
    else
        self.e:play(a.clip, { fade = a.fade or 0.12, speed = a.speed or 1 })
    end
end

-- Beliebige Aktion ohne Schaden. name = Zustand, o = { speed, fade, invuln = {von, bis}, hold }
function F:action(name, clip, o)
    o = o or {}
    self.state, self.act, self.free, self.t, self.turning = name, o, false, 0, o.turn or 0
    self.e:attack_end()
    self.e.vel = v3()
    self.e:play(clip, { fade = o.fade or 0.1, speed = o.speed or 1, hold = o.hold })
end

-- Dasselbe, aber die Engine sucht die Animation: what = "dodge", o dazu { way, to, yaw, push, at, within, most }.
-- Gibt ihre Dauer und ihren Namen zurück
function F:choose(name, what, o)
    o = o or {}
    self.state, self.act, self.free, self.t, self.turning = name, o, false, 0, o.turn or 0
    self.e:attack_end()
    self.e.vel = v3()
    local task = { ["until"] = o["until"], hold = o.hold, fade = o.fade, speed = o.speed }
    task.within, task.most = o.within, o.most
    task.way, task.to, task.yaw, task.push, task.at = o.way, o.to, o.yaw, o.push, o.at
    return self.e:act(what, task)
end

function F:reset()
    self.state, self.act, self.free = "frei", nil, true
    self.e:attack_end()
end

-- Auch wer aus der Szene verschwand, kämpft nicht mehr
function F:dead() return self.hp <= 0 or not self.e.alive end
-- Darf jetzt etwas Neues beginnen?
function F:ready() return self.free and not self:dead() and self.state ~= "taumeln" end
function F:heal(n) self.hp = math.min(self.max_hp, self.hp + n) end

function F:update(dt, target)
    if not self.e.alive then return end
    self.t += dt
    self.invuln = math.max(0, self.invuln - dt)
    if self.t > 1.5 or self.free then self.poise = math.min(self.max_poise, self.poise + self.poise_regen * dt) end
    self.shown = if self.shown > self.hp then math.max(self.hp, self.shown - self.max_hp * 0.35 * dt) else self.hp
    local a = self.act
    if a then
        if a.invuln and self.t >= a.invuln[1] and self.t < a.invuln[2] then
            self.invuln = math.max(self.invuln, 0.02)
        end
        if self.turning > 0 and target and target.alive then
            turn(self.e, yaw_to(self.e.pos, target.pos), self.turning, dt)
        end
    end
end

on("anim", function(ev)
    local f = M.of(ev.who)
    if not f or not f.e.alive then return end
    if ev.name == "an" and f.act and f.act.damage then
        local key = f.e:attack({ radius = f.act.radius, bone = f.act.bone })
        f.hits[key] = f.act
        audio:play(f.act.swing or "hieb", { pos = f.e.pos, pitch = (f.act.pitch or 1) * rand(0.94, 1.06), vol = 0.8 })
    elseif ev.name == "aus" then
        f.e:attack_end()
    elseif ev.name == "frei" then
        f.free = true
    elseif ev.name == "drehen_aus" then
        f.turning = 0
    end
    emit("clip:" .. ev.name, { f = f, value = ev.value })
end)

on("done", function(ev)
    local f = M.of(ev.who)
    if f and not f:dead() and f.state ~= "szene" then f:reset() end
end)

-- Schaden zufügen. Meldet emit("damage", { f=, by=, amount=, pos=, dir=, act= }) und emit("dodged", …)
function M.damage(f, by, act, pos, dir)
    if f:dead() then return end
    if f.invuln > 0 then
        emit("dodged", { f = f, by = by, act = act })
        return
    end
    local amount = act.damage * (by and by.power or 1)
    f.hp = math.max(0, f.hp - amount)
    f.poise -= act.poise or act.damage
    -- Der Angreifer kann inzwischen weg sein, seine Granate fliegt noch
    local push = flat(f.e.pos - (by and by.e.alive and by.e.pos or pos))
    push = if vector.magnitude(push) > 0.01 then vector.normalize(push) else v3()
    f.e:flinch((push * 2 + dir) * 1.6 * (act.knock or 1), pos)
    time:hitstop(act.stop or 0.06)
    cam:shake(act.shake or 0.3)
    if act.sound then audio:play(act.sound, { pos = pos }) end
    emit("damage", { f = f, by = by, amount = amount, pos = pos, dir = dir, act = act })
    -- `f.dying(f, by)` gibt true zurück, wenn er davon nicht stirbt
    if f.hp <= 0 and f.dying and f.dying(f, by) then return end
    if f.hp <= 0 then
        -- Wer auf "damage" hört, kann ihn schon weggeräumt haben
        if f.e.alive then f.e:attack_end() end
        f.state, f.free = "tot", false
        emit("death", { f = f, by = by })
    elseif f.poise <= 0 then
        f.poise = f.max_poise
        emit("stagger", { f = f, by = by, act = act, push = push })
    end
end

on("hit", function(ev)
    local by, f = M.of(ev.who), M.of(ev.target)
    if not by or not f or by.team == f.team then return end
    local act = by.hits[ev.key]
    if act then M.damage(f, by, act, ev.pos, ev.dir) end
end)

return M
