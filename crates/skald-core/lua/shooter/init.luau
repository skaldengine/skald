-- Schützen: Figuren, die laufen, zielen, schießen, werfen und Fähigkeiten benutzen, in Ich- und Verfolgeransicht.
-- Wer sie steuert, ist gleich: Jeder bekommt in jedem Schritt einen Befehl. Beschreibung in docs/en/weapons.md
local arms = require("skald/arms")
local combat = require("skald/combat")
local ability = require("skald/ability")
local walk = require("skald/shooter/walk")
local fire = require("skald/shooter/fire")
local show = require("skald/shooter/show")
local far = require("skald/shooter/far")
local ride = require("skald/shooter/ride")
local M = { list = {}, seats = {}, friendly = 0, decides = true, quiet = false, arms = arms, ability = ability }
local by_id = {}
local S = {}
S.__index = S

M.NOTHING = { x = 0, y = 0, yaw = 0, pitch = 0 }
local DEFAULT = { hp = 100, armour = 0, speed = 3.8, run = 5.6, sneak = 1.9, jump = 4.4, eye = 1.62, low = 1.08 }
local KNOWN = { team = true, weapons = true, abilities = true, seed = true, name = true, pools = true, quiet = true }

-- Ein Platz vor dem Bildschirm wird frei
function M.stand(seat)
    local n = table.find(M.seats, seat)
    if n then table.remove(M.seats, n) end
    if M.player == seat.me then M.player = nil end
    seat.leave()
end
function M.of(e) return e and by_id[e.id] end

-- Aus einer Figur einen Schützen machen
function M.new(e, o)
    o = o or {}
    for k in o do
        if not KNOWN[k] and DEFAULT[k] == nil then error(`shooter.new: unknown option '{k}'`, 0) end
    end
    local s = setmetatable({ e = e, name = o.name or e.name, team = o.team or "", harm = {}, kit = o }, S)
    for k, v in DEFAULT do
        s[if k == "eye" then "eye_height" else k] = o[k] or v
    end
    s.f = combat.of(e) or combat.fighter(e, { hp = s.hp, team = s.team, poise = 1e6 })
    s.f.team = s.team
    s.u = ability.of(e)
    s.u.own = true
    for n, p in o.pools or {} do
        s.u:pool(n, p)
    end
    s.arms = arms.hold(o.weapons or {}, o.seed or e.id)
    s.s = { yaw = e.yaw, pitch = 0, duck = 0, armour = s.armour, shield = 0, push = v3(), dead = 0, strike = 0 }
    for _, n in o.abilities or {} do
        s.u:learn(n)
    end
    by_id[e.id] = s
    table.insert(M.list, s)
    if not M.quiet and not o.quiet then show.new(s) end
    return s
end
function M.remove(s)
    ride.leave(s, 0)
    if s.seat then M.stand(s.seat) end
    show.remove(s)
    by_id[s.e.id] = nil
    ability.forget(s.e)
    local i = table.find(M.list, s)
    if i then table.remove(M.list, i) end
    i = table.find(combat.list, s.f)
    if i then table.remove(combat.list, i) end
end

-- Stellen und Richtungen --------------------------------------------------
function S:eye()
    if self.ride then return ride.eye(self) end
    return self.e.smooth_pos + v3(0, lerp(self.eye_height, self.low, smooth(self.s.duck)) * self.e.scale, 0)
end
function M.ahead(yaw, pitch)
    local y, p = math.rad(yaw), math.rad(pitch)
    return v3(-math.sin(y) * math.cos(p), math.sin(p), -math.cos(y) * math.cos(p))
end
-- Wohin die Waffe zeigt, mit Rückstoß
function S:aim() return M.ahead(self.s.yaw + self.arms.rx, self.s.pitch + self.arms.ry) end
function S:muzzle() return show.muzzle(self) end
function S:weapon() return arms.now(self.arms) end
function S:dead() return self.f:dead() end
function S:spread() return arms.spread(self.arms) end
function S:tempo() return dist(self.e.vel, v3()) end

-- Ausrüstung --------------------------------------------------------------
function S:give(name) return arms.give(self.arms, name) end
function S:drop(name) arms.drop(self.arms, name) end
function S:take(slot) self.take_slot = slot end
-- Andere Ausrüstung: { weapons, abilities, armour, hp, speed … }
function S:equip(o)
    self.arms = arms.hold(o.weapons or {}, self.arms.seed)
    for n in self.u.s.cool do
        self.u:forget(n)
    end
    for _, n in o.abilities or {} do
        self.u:learn(n)
    end
    for k, v in DEFAULT do
        if o[k] then self[k == "eye" and "eye_height" or k] = o[k] end
    end
    self.f.max_hp = self.hp
    show.changed(self)
end
function S:respawn(pos, yaw)
    -- Ohne Stelle: Der Server hat sie schon hingestellt, hier fehlt nur der Rest
    if pos then
        ride.leave(self, 0)
        self.e.solid, self.e.hurtable, self.e.frozen, self.e.visible = true, true, false, true
        self.e:stop(0)
        self.e:teleport(pos, yaw)
    end
    self.f.hp, self.f.shown, self.f.max_hp = self.hp, self.hp, self.hp
    self.f:reset()
    local s = self.s
    s.armour, s.duck, s.push, s.dead, s.strike, s.pitch = self.armour, 0, v3(), 0, 0, 0
    s.yaw = yaw or s.yaw
    self.harm = {}
    arms.fill(self.arms)
    self.u:reset()
    show.risen(self)
    emit("rise", { s = self })
end

-- Schaden -----------------------------------------------------------------
local function helpers(s, by)
    local out = {}
    for who, h in s.harm do
        if who ~= by and h.n >= 25 and time.now - h.t < 10 then table.insert(out, who) end
    end
    table.sort(out, function(a, b) return a.e.id < b.e.id end)
    return out
end
-- o: { by, zone, pos, dir, weapon, armour (Anteil, der sie umgeht), dist, type, push }
function S:hurt(amount, o)
    o = o or {}
    -- Gerade steht die Welt dort, wo ein Mitspieler sie sah: Schaden kommt danach
    if M.later then
        table.insert(M.later, function() self:hurt(amount, o) end)
        return 0
    end
    if not M.decides or self:dead() or self.s.shield > 0 or amount <= 0 then return 0 end
    local by = o.by
    if by and by ~= self and by.team ~= "" and by.team == self.team then
        amount *= M.friendly
        if amount <= 0 then return 0 end
    end
    if by then amount = by.u:stat("damage", amount) end
    amount = self.u:soften(amount, o.type)
    local plate = math.min(self.s.armour, amount * (1 - (o.armour or 0.5)))
    self.s.armour -= plate
    local through = math.min(amount - plate, self.f.hp)
    local pos, dir = o.pos or self:eye(), o.dir or UP
    self.u:interrupt("hurt")
    if by and by ~= self then
        local h = self.harm[by] or { n = 0, t = 0 }
        h.n, h.t = h.n + through, time.now
        self.harm[by] = h
    end
    if o.push and o.push ~= 0 then walk.push(self, dir * o.push) end
    local act = { damage = through, poise = 0, stop = 0, shake = 0, knock = clamp(amount / 60, 0.1, 0.8), gun = true }
    combat.damage(self.f, by and by.f, act, pos, dir)
    emit("hurt", {
        s = self, who = self.e, by = by, amount = through, armour = plate, zone = o.zone, pos = pos, dir = dir,
        weapon = o.weapon,
    })
    if self:dead() then
        local d = o.dist or (by and dist(by.e.pos, self.e.pos)) or 0
        emit("down", {
            s = self, by = by, weapon = o.weapon, zone = o.zone, dist = d, assists = helpers(self, by), dir = dir,
            pos = pos,
        })
        self.u:reset()
        ride.leave(self, 0)
        show.fallen(self, dir, o)
    end
    return through + plate
end
-- Ein Schritt --------------------------------------------------------------
local function use(s, c)
    local n = c.ability
    if n and n ~= s.key then
        local k = ability.load(n)
        local o = { dir = s:aim(), from = s:eye() }
        if k.target == "point" then
            local h = world:ray(o.from, o.dir, k.range)
            o.pos = if h then h.pos + h.normal * 0.05 else v3(1, 0, 1) * (o.from + o.dir * k.range)
        elseif k.target == "enemy" or k.target == "friend" then
            local h = world:shoot({ from = o.from, dir = o.dir, range = k.range, by = s.e, width = 0.35 })[1]
            o.target = h and h.zone and h.entity or nil
            if k.target == "friend" and not o.target then o.target = s.e end
        elseif #k.effect > 0 and k.effect[1].kind == "dash" and (c.x ~= 0 or c.y ~= 0) then
            o.dir = dir_of(s.s.yaw) * c.y + dir_of(s.s.yaw - 90) * c.x
        end
        s.u:use(n, o)
    elseif not n and s.key then
        s.u:release()
    end
    s.key = n
end
-- Einen Schützen einen Schritt weiterrechnen. Alles hängt nur an Zustand, Befehl und Zeit
function S:step(c, dt)
    if dt <= 0 then return end
    local s = self.s
    s.shield = math.max(0, s.shield - dt)
    self.f:update(dt)
    if self:dead() then
        self.using = false
        s.dead += dt
        self.e.vel = v3()
        show.tick(self, dt)
        return
    end
    if self.held then
        -- Vor der Runde: umsehen ja, sonst nichts
        c = { x = 0, y = 0, yaw = c.yaw, pitch = c.pitch, slot = c.slot, aim = false }
    end
    -- Ein leerer Befehl heißt: stehen und weiter dorthin schauen
    if not (c.x and c.y and c.yaw and c.pitch) then
        c = table.clone(c)
        c.x, c.y, c.yaw, c.pitch = c.x or 0, c.y or 0, c.yaw or s.yaw, c.pitch or s.pitch
    end
    s.yaw, s.pitch = c.yaw % 360, clamp(c.pitch, -85, 85)
    self.using = c.use or false
    ability.step(self.u, dt)
    if self.u:has("stun") then c = { x = 0, y = 0, yaw = c.yaw, pitch = c.pitch } end
    ride.ask(self, c)
    if self.ride then
        ride.step(self, c, dt)
    else
        use(self, c)
        walk.step(self, c, dt)
    end
    if self.take_slot then
        c = table.clone(c)
        c.slot, self.take_slot = self.take_slot, nil
    end
    local body = {
        speed = self:tempo(), grounded = self.e.grounded, crouch = s.duck > 0.5, runs = s.runs,
        busy = self.busy or self.u:has("stun") or self.u:has("disarm") or not ride.armed(self),
    }
    if (c.fire or c.aim) and s.shield > 0 and c.fire then s.shield = 0 end
    for _, ev in arms.step(self.arms, c, dt, body) do
        ev.s, ev.weapon = self, arms.now(self.arms)
        if ev.kind == "fire" then
            fire.shot(self, ev)
        else
            show.event(self, ev)
            emit(ev.kind, { s = self, weapon = ev.weapon.name })
        end
    end
    fire.step(self, dt)
    show.tick(self, dt)
end
-- Alle: der Spieler, Testspieler und wer sonst einen Befehl hat
function M.update(dt)
    for _, s in table.clone(M.list) do
        -- `true`: `skald/match/drive` hat ihn schon bewegt. "far": Das rechnet der Server
        if s.led then
            if s.led == "far" then far.step(s, dt) end
            continue
        end
        local c = s.command
        if type(c) == "function" then c = c(s, dt) end
        s:step(c or { x = 0, y = 0, yaw = s.s.yaw, pitch = s.s.pitch }, dt)
    end
    if #ride.list > 0 then ride.update(dt) end
    ability.world(dt)
    for _, u in ability.list do
        if not u.own then ability.step(u, dt) end
    end
    for _, p in M.seats do
        p.update(dt)
    end
end
function M.draw() end
-- Wer mitfährt, sieht von dort, wo das Fahrzeug nach diesem Schritt ist
on_draw(function()
    for _, p in M.seats do p.late() end
end, -100)
-- Diese Figur gehört dem Spieler dieses Rechners. o: { view = "first" oder "third", fov }. Auf einem geteilten
-- Bildschirm dazu `pane`, sein Bild, und `input`, sein Gerät
function M.play(s, o)
    o = o or {}
    local n = o.pane or 1
    local p = M.seats[n] or (if n == 1 then require("skald/shooter/play") else require("skald/shooter/seat")())
    if n == 1 then M.player = s end
    M.seats[n] = p
    p.start(s, o)
    return p
end
function M.command() return require("skald/shooter/play").command() end

fire.setup(M)
require("skald/shooter/skills")(M)
show.setup(M)
walk.setup(M)
ride.setup(M)
far.setup(M)
return M
