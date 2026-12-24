-- Fähigkeiten: Kosten, Abklingzeit, Wirkzeit, Ziele, Effekte, Zustände. Für Spiele jeder Art, siehe
-- docs/en/abilities.md. Kein Zufall und keine Uhr: gleiche Eingaben, gleiches Ergebnis.
local combat = require("skald/combat")
local desc = require("skald/ability/desc")
local buffs = require("skald/ability/buffs")
local kinds = require("skald/ability/kinds")
local shell = require("skald/arms/shell")
local parts = require("skald/parts")
local M = { list = {}, kinds = kinds, calls = kinds.calls, zones = kinds.zones }
local by_id = {}
local U = {}
U.__index = U

M.load, M.define, M.check, M.define_buff, M.keys = desc.load, desc.define, desc.check, desc.define_buff, desc.kind

-- Was eine Figur kann. Entsteht beim ersten Fragen
function M.of(e, quiet)
    local u = by_id[e.id]
    if u or quiet then return u end
    u = setmetatable({ e = e, s = { cool = {}, wait = {}, buffs = {}, pools = {}, recover = 0 } }, U)
    by_id[e.id] = u
    table.insert(M.list, u)
    return u
end
function M.forget(e)
    local u = by_id[e.id]
    if not u then return end
    buffs.hush(u)
    by_id[e.id] = nil
    table.remove(M.list, table.find(M.list, u))
end
function M.team(e)
    local f = combat.of(e)
    if f then return f.team end
    local h = parts.of(e, "health")
    return if h then h.team else ""
end
function M.alive(e)
    if not e.alive then return false end
    local f = combat.of(e)
    if f then return not f:dead() end
    local h = parts.of(e, "health")
    return not (h and h.dead)
end
-- Schaden und Heilung. Ein Spiel darf beides ersetzen
function M.hurt(e, amount, x)
    if not e.alive then return end
    local f = combat.of(e)
    if not f then
        -- `over`: Schaden mit der Zeit. Er macht nicht unverwundbar und lässt niemanden zucken
        local o = { by = x.by, dir = x.dir, over = x.over, kind = x.desc and x.desc.type }
        require("skald/health").hurt(e, amount, o)
        return
    end
    local act = { damage = amount, poise = 0, stop = 0, shake = 0, knock = 0.4 }
    combat.damage(f, x.by and combat.of(x.by), act, e.pos + v3(0, 1.1, 0), x.dir or UP)
end
function M.heal(e, amount)
    local f = combat.of(e)
    if not f then
        if e.alive then require("skald/health").heal(e, amount) end
    elseif not f:dead() then
        f:heal(amount)
    end
end
-- Wen eine Fähigkeit überhaupt treffen kann
function M.bodies()
    local out = {}
    for _, f in combat.list do
        if f.e.alive then table.insert(out, f.e) end
    end
    for _, h in parts.all("health") do
        if not combat.of(h.e) then table.insert(out, h.e) end
    end
    return out
end

local foe, sees = require("skald/ability/run")(M, by_id)

-- Vorräte ------------------------------------------------------------------
function U:pool(name, o)
    o = o or {}
    local p = { max = o.max or 100, regen = o.regen or 0, wait = o.wait or 0, since = 99 }
    p.at = o.start or p.max
    self.s.pools[name] = p
    self.pools = self.s.pools
    return p
end
function U:learn(name)
    local a = desc.load(name)
    if not self.s.cool[name] then self.s.cool[name] = { n = a.charges, t = 0 } end
end
function U:forget(name) self.s.cool[name] = nil end
function U:has(what) return buffs.has(self, what) end
function U:stat(name, base) return buffs.stat(self, name, base) end
function U:buff(name, o)
    if o and type(o.by) == "userdata" then o.by = o.by.id end
    return buffs.add(self, name, o)
end
function U:unbuff(name) buffs.remove(self, name) end
function U:cleanse(tag) buffs.cleanse(self, tag) end
function U:soften(n, kind) return buffs.soften(self, n, kind) end
function U:left(name)
    local c = self.s.cool[name]
    if not c then return 0, 0 end
    return c.t, c.n
end
function U:reset()
    buffs.clear(self)
    self.s.casting, self.s.dash, self.s.recover, self.s.wait = nil, nil, 0, {}
    self.casting, self.next = nil, nil
    for n, c in self.s.cool do
        c.n, c.t = desc.load(n).charges, 0
    end
    for _, p in self.s.pools do
        p.at = p.max
    end
end

-- Benutzen -----------------------------------------------------------------
function U:can(name, o)
    o = o or {}
    local a, c = desc.load(name), self.s.cool[name]
    if not c then return false, "unknown" end
    if self.s.casting or self.s.recover > 0 then return false, "busy" end
    for _, t in a.blocked do
        if self:has(t) then return false, "blocked" end
    end
    for _, t in a.needs do
        if not self:has(t) then return false, "blocked" end
    end
    if c.n <= 0 then return false, "cooldown" end
    if a.group.name and (self.s.wait[a.group.name] or 0) > 0 then return false, "cooldown" end
    for p, n in a.cost do
        local have = self.s.pools[p]
        if not have or have.at < n then return false, "cost" end
    end
    local eye = self.e.pos + v3(0, 1.5, 0)
    if a.target == "enemy" or a.target == "friend" then
        local t = o.target
        if not t or not M.alive(t) or (a.target == "enemy") ~= foe(self.e, t) then return false, "target" end
        if dist(t.pos, self.e.pos) > a.range then return false, "range" end
        if a.sight and not sees(eye, t.pos + v3(0, 1.2, 0)) then return false, "sight" end
    elseif a.target == "point" then
        if not o.pos then return false, "target" end
        if dist(o.pos, self.e.pos) > a.range then return false, "range" end
        if a.sight and not sees(eye, o.pos + v3(0, 0.3, 0)) then return false, "sight" end
    end
    return true
end
local function phase(u, k, at)
    if not u.e.alive then return end
    local a = desc.load(k.name)
    -- Ein Ziel, das inzwischen fort ist: dorthin, wo es zuletzt stand
    local on = k.target
    if on and on.alive then k.last = on.pos end
    M.run(a.effect, u, {
        at = at, on = on, dir = k.dir, from = k.from, name = k.name,
        pos = k.last or k.pos or u.e.pos,
    })
end
local function pay(u, a)
    local c = u.s.cool[a.name]
    if c.n == a.charges then c.t = u:stat("cooldown", a.cooldown) end
    c.n -= 1
    for p, n in a.cost do
        u.s.pools[p].at -= n
        u.s.pools[p].since = 0
    end
    if a.group.name then u.s.wait[a.group.name] = a.group.secs or 1 end
end
local function finish(u, how)
    local k = u.s.casting
    if not k then return end
    u.s.casting, u.casting = nil, nil
    local a = desc.load(k.name)
    phase(u, k, "end")
    u.s.recover = a.recover
    emit("ability", { u = u, name = k.name, phase = how or "end" })
end
-- o: { pos, dir, target, from }. true, oder false und warum
function U:use(name, o)
    o = o or {}
    -- sure: Ein anderer hat es schon geprüft, hier wird es nur gezeigt
    local ok, why = true, nil
    if o.sure then self.s.casting, self.s.recover = nil, 0 else ok, why = self:can(name, o) end
    local a = desc.load(name)
    if not ok then
        if (why == "busy" or why == "cooldown") and a.queue > 0 and self.s.cool[name] then
            self.next = { name = name, o = o, left = a.queue }
        end
        return false, why
    end
    self.next = nil
    if not o.sure then pay(self, a) end
    local k = {
        name = name, t = 0, secs = a.cast, hold = a.hold, tick = a.every, held = true, pos = o.pos, target = o.target,
        dir = o.dir or self.e.forward, from = o.from,
    }
    self.s.casting, self.casting = k, k
    if a.clip ~= "" then M.act(self, a) end
    if a.sound ~= "" then audio:play(a.sound, { on = self.e }) end
    emit("ability", { u = self, name = name, phase = "start" })
    phase(self, k, "start")
    if a.cast <= 0 and self.s.casting == k then M.advance(self, 0) end
    return true
end
-- Bewegung am Anfang. `skald/shooter` nimmt dafür eine Ebene, damit die Beine weiterlaufen
function M.act(u, a) u.e:play(a.clip, { fade = 0.1 }) end
function U:release()
    if self.s.casting then self.s.casting.held = false end
end
function U:interrupt(why)
    local k = self.s.casting
    if k and table.find(desc.load(k.name).breaks, why) then finish(self, "broken") end
end
-- Anteil am Tempo, solange etwas läuft
function U:pace()
    local k = self.s.casting
    return if k then desc.load(k.name).move else 1
end

function M.advance(u, dt)
    local k = u.s.casting
    if not k then return end
    local a = desc.load(k.name)
    k.t += dt
    if not k.done and k.t >= k.secs then
        k.done = true
        phase(u, k, "cast")
        emit("ability", { u = u, name = k.name, phase = "cast" })
        -- Der eigene Effekt darf ihn schon beendet haben
        if u.s.casting ~= k then return end
        if k.hold <= 0 then return finish(u) end
    end
    if k.done then
        k.tick -= dt
        while k.tick <= 0 and u.s.casting == k do
            k.tick += a.every
            phase(u, k, "tick")
        end
        if (not k.held or k.t >= k.secs + k.hold) and u.s.casting == k then finish(u) end
    end
end
local function step(u, dt)
    if not u.e.alive then return M.forget(u.e) end
    local s = u.s
    for n, c in s.cool do
        local a = desc.load(n)
        if c.n < a.charges then
            c.t -= dt
            if c.t <= 0 then
                c.n += 1
                c.t = if c.n < a.charges then c.t + u:stat("cooldown", a.cooldown) else 0
            end
        end
    end
    for g, t in s.wait do
        s.wait[g] = math.max(0, t - dt)
    end
    s.recover = math.max(0, s.recover - dt)
    for _, p in s.pools do
        p.since += dt
        if p.since >= p.wait then p.at = math.min(p.max, p.at + p.regen * dt) end
    end
    if s.dash then
        s.dash.left -= dt
        if s.dash.left <= 0 then s.dash = nil end
    end
    buffs.step(u, dt)
    M.advance(u, dt)
    if u.next and u.e.alive then
        local n = u.next
        n.left -= dt
        if n.left <= 0 then
            u.next = nil
        elseif u:can(n.name, n.o) then
            u:use(n.name, n.o)
        end
    end
end
-- Einen einzelnen oder alle. `skald/shooter` rechnet seine selbst
M.step = step
function M.others(dt)
    M.at = time.now
    for _, u in table.clone(M.list) do
        -- Mit dem Ding vergehen auch seine Zustände
        if not u.e.alive then M.forget(u.e) elseif not u.own then step(u, dt) end
    end
end
function M.update(dt)
    M.others(dt)
    M.world(dt)
end
-- Zonen und Geschosse gehören niemandem
function M.world(dt)
    kinds.step(dt)
    shell.update(dt)
end
function M.clear()
    kinds.clear()
    shell.clear()
    for _, u in table.clone(M.list) do
        u:reset()
    end
end

return M
