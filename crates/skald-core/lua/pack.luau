-- Rudel: Tiere jagen gemeinsam. Sie schleichen sich an, kreisen die Beute ein, greifen von der Seite und von hinten an,
-- weichen zurück, setzen einer fliehenden Beute nach, heulen und geben auf, wenn es zu teuer wird.
-- Jedes Tier ist ein Kämpfer aus skald/combat. Alles Zufällige kommt aus rand().
local combat, beast = require("skald/combat"), require("skald/beast")
local M = { list = {} }
local P = {}
P.__index = P

local DEFAULT = {
    sight = 26, -- ab hier bemerken sie die Beute
    ring = 5.2, -- Abstand beim Einkreisen
    attackers = 2, -- so viele greifen zugleich an
    pause = { 1.2, 3.0 }, -- Sekunden zwischen zwei Angriffen
    walk = 1.1,
    trot = 2.9,
    run = 9.0,
    turn = 150, -- Grad je Sekunde im Trab, schneller läuft es sich in weiteren Bögen
    leap = 3.4, -- aus dieser Entfernung springen sie zu
    brave = 0.3, -- unter diesem Anteil Leben zieht sich ein Tier zurück
    moral = 0.5, -- fällt so ein Anteil des Rudels, flieht der Rest
    keep = false, -- keep(to, w) = wohin statt `to`, damit kein Tier in einen Bach oder gegen eine Wand rennt
    howl = 0, -- Sekunden bis zum nächsten Heulen beim Umherziehen, 0 = nur zu Beginn der Jagd
    bite = { clip = "bite", damage = 9, bone = "jaw", radius = 0.2, turn = 220, knock = 1 },
    lunge = { clip = "lunge", damage = 16, bone = "jaw", radius = 0.24, turn = 120, knock = 1.6 },
    clips = { howl = "howl", growl = "growl", hurt = "hurt", die = "die", rest = "rest" },
}

-- wolves: Liste von Kämpfern, die erste führt. o: Werte aus DEFAULT, dazu home = Mitte des Reviers und roam = Umkreis
function M.new(wolves, o)
    if #wolves == 0 then error("pack.new needs at least one fighter", 2) end
    local p = setmetatable({ all = {}, prey = nil, mood = "roam", next = 1.5, t = 0, spin = 1, last = 0 }, P)
    for k, v in DEFAULT do
        p[k] = if o and o[k] ~= nil then o[k] else v
    end
    p.home, p.roam = o and o.home or wolves[1].e.pos, o and o.roam or 14
    for i, f in wolves do
        local w = { f = f, e = f.e, nr = i, does = "roam", t = 0, speed = 0, wait = rand(0, 2), goal = f.e.pos }
        w.bias, w.pace = rand(-1, 1), rand(0.93, 1.07)
        table.insert(p.all, w)
    end
    p.count = #wolves
    table.insert(M.list, p)
    return p
end

function M.clear() M.list = {} end
local function change(w, what)
    w.does, w.t = what, if w.does == what then w.t else 0
end

function P:steer(w, to, speed, dt)
    if self.keep then to = self.keep(to, w) end
    return beast.steer(w, to, speed, { turn = self.turn, others = self.all }, dt)
end

function P:hunt(prey)
    if self.prey == prey then return end
    self.prey = prey
    self.mood, self.t, self.next = if prey then "stalk" else "roam", 0, rand(1.0, 2.0)
    for _, w in self.all do
        w.e:look(prey)
        change(w, self.mood)
    end
    emit("pack", { pack = self, mood = self.mood })
end

local function living(p)
    local out = {}
    for _, w in p.all do
        if not w.f:dead() and w.e.alive then table.insert(out, w) end
    end
    return out
end

-- Der Reihe nach einstimmen, das Leittier beginnt
function P:sing()
    for i, w in living(self) do
        w.sing = if i == 1 then 0.01 else rand(0.6, 2.2) + i * 0.35
    end
end

local function play(w, name, o) return if name then w.e:play(name, o) else 0 end
-- Plätze im Ring: nach der Richtung sortiert verteilen, so kreuzt niemand den Weg eines anderen
function P:slots(list, dt)
    local prey = self.prey
    if self.t > self.last + 6 then
        self.last = self.t + rand(-1.5, 1.5)
        if rand() < 0.35 then self.spin = -self.spin end
    end
    self.angle = (self.angle or rand(0, 360)) + self.spin * dt * 17
    for _, w in list do
        w.bear = wrap(yaw_to(prey.pos, w.e.pos) - self.angle) % 360
    end
    table.sort(list, function(a, b) return if a.bear == b.bear then a.nr < b.nr else a.bear < b.bear end)
    for i, w in list do
        local a = self.angle + (i - 0.5) * 360 / #list + w.bias * 14
        -- Vor dem Gesicht der Beute halten sie mehr Abstand als in ihrem Rücken
        local front = math.max(0, vector.dot(dir_of(a), dir_of(prey.yaw)))
        local r = self.ring * (0.82 + 0.38 * front + 0.07 * math.sin(self.t * 0.7 + w.nr * 2.1))
        w.slot, w.front = prey.pos + dir_of(a) * r, front
    end
end

-- Wer greift an? Am liebsten, wer nah und außerhalb des Blickfelds ist
function P:choose(list, dt)
    self.next -= dt
    local busy = 0
    for _, w in list do
        if w.does == "attack" or w.does == "close" then busy += 1 end
    end
    local best, score
    if self.next > 0 or busy >= self.attackers then return end
    for _, w in list do
        if w.does == "circle" and w.wait <= 0 then
            local way = flat(w.e.pos - self.prey.pos)
            local s = vector.magnitude(way) + 4 * vector.dot(vector.normalize(way), dir_of(self.prey.yaw))
            if not score or s < score then
                best, score = w, s
            end
        end
    end
    if best then
        change(best, "close")
        -- Manchmal nur ein Scheinangriff, der die Beute herumdreht
        best.feint = rand() < 0.28
        self.next = if best.feint then rand(0.3, 0.8) else rand(self.pause[1], self.pause[2])
    end
end

function P:fight(w, dt)
    local prey, e = self.prey, w.e
    local d = dist(e.pos, prey.pos)
    local room = d - (w.room or 0)
    if w.does == "stalk" then
        -- Geduckt heran, von verschiedenen Seiten
        local a = yaw_to(prey.pos, e.pos) + (w.nr - (self.count + 1) / 2) * 9
        self:steer(w, prey.pos + dir_of(a) * self.ring, if d > self.ring * 2.4 then self.trot else self.walk, dt)
        if d < self.ring * 1.35 or self.t > 9 then self.mood = "circle" end
        if self.mood ~= "stalk" then change(w, "circle") end
    elseif w.does == "circle" then
        w.wait -= dt
        w.slot = w.slot or e.pos -- noch keinen Platz hat, wer erst in diesem Bild dazukommt
        local off = dist(e.pos, w.slot)
        if off < 0.8 and w.wait > 0.6 then
            beast.halt(w, dt)
            beast.face(w, prey.pos, dt)
            if w.t > 1.5 and rand() < dt * 0.25 then
                play(w, self.clips.growl, { fade = 0.25 })
                emit("pack_growl", { pack = self, who = e })
            end
        else
            -- Nie durch die Beute hindurch: außen herum
            local to = w.slot
            local side = wrap(yaw_to(prey.pos, w.slot) - yaw_to(prey.pos, e.pos))
            if math.abs(side) > 40 then
                to = prey.pos + dir_of(yaw_to(prey.pos, e.pos) + clamp(side, -40, 40)) * self.ring * 1.1
            end
            local hurry = if off > self.ring * 1.5 then self.run elseif off > 2.2 then self.trot else self.walk * 1.4
            self:steer(w, to, hurry, dt)
        end
    elseif w.does == "close" then
        self:steer(w, prey.pos + prey.vel * 0.25, self.run * 0.8, dt)
        local ahead = math.abs(wrap(yaw_to(e.pos, prey.pos) - e.yaw))
        if w.feint and room < self.leap * 0.95 then
            change(w, "back")
            emit("pack_growl", { pack = self, who = e })
        elseif room < self.leap and ahead < 24 then
            change(w, "attack")
            w.f:attack(if room < self.leap * 0.55 then self.bite else self.lunge)
        elseif w.t > 4 then
            change(w, "circle")
        end
    elseif w.does == "attack" and w.f:ready() then
        w.speed = vector.magnitude(e.vel)
        change(w, "back")
    elseif w.does == "back" then
        -- Im Bogen wieder hinaus, nicht rückwärts
        local out = yaw_to(prey.pos, e.pos) + (if w.bias >= 0 then 50 else -50)
        self:steer(w, prey.pos + dir_of(out) * self.ring * 1.25, self.trot * 1.5, dt)
        if d > self.ring * 0.95 or w.t > 3 then
            w.wait = rand(self.pause[1], self.pause[2])
            change(w, "circle")
        end
    end
end

-- Die Beute läuft davon: zwei schneiden ihr den Weg ab, die anderen bleiben ihr an den Hinterläufen
function P:chase(w, i, dt)
    local prey, e = self.prey, w.e
    local d = dist(e.pos, prey.pos)
    local v = flat(prey.vel)
    local speed = vector.magnitude(v)
    local way = if speed > 0.5 then v / speed else dir_of(prey.yaw)
    local side = v3(-way.z, 0, way.x) * (if i % 2 == 0 then 1 else -1)
    local to = if i <= 2
        then prey.pos + v * clamp(d / self.run, 0.2, 1.4) + side * 1.7
        else prey.pos - way * (0.6 + 0.8 * (i - 3)) + side * 1.1
    self:steer(w, to, self.run * (if d > 9 then 1.1 else 1), dt)
    local ahead = math.abs(wrap(yaw_to(e.pos, prey.pos) - e.yaw))
    self.next -= dt
    if self.next < 0 and d - (w.room or 0) < self.leap * 0.8 and ahead < 40 and w.f:ready() then
        self.next = rand(self.pause[1], self.pause[2]) * 0.7
        change(w, "attack")
        w.f:attack(self.lunge)
    end
end

function P:wander(w, dt)
    w.wait -= dt
    if w.wait > 0 then return beast.halt(w, dt) end
    if self:steer(w, w.goal, if w.nr == 1 then self.walk else self.walk * 1.2, dt) < 1.2 or w.t > 12 then
        local lead = self.all[1]
        local mid = if w.nr == 1 or lead.f:dead() then self.home else lead.goal
        w.goal = mid + dir_of(rand(0, 360)) * rand(1.5, if w.nr == 1 then self.roam else 5)
        w.wait, w.t = rand(0.5, 4), 0
    end
end

function P:update(dt)
    self.t += dt
    local list = living(self)
    local prey = self.prey
    if prey and (not prey.alive or (combat.of(prey) and combat.of(prey):dead())) then
        self:hunt(nil)
        self:sing()
        prey = nil
    end
    if #list <= self.count * (1 - self.moral) and self.mood ~= "flee" then
        self.mood = "flee"
        emit("pack", { pack = self, mood = "flee" })
    end
    local fast = prey ~= nil and vector.magnitude(prey.vel) > self.trot * 1.25
    self.fleeing = damp(self.fleeing or 0, if fast then 1 else 0, 2, dt)
    if prey and self.mood == "circle" then
        self:slots(list, dt)
        self:choose(list, dt)
    end
    for i, w in list do
        w.t += dt
        w.f:update(dt, prey)
        if w.sing then
            w.sing -= dt
            if w.sing <= 0 and w.f:ready() then
                w.sing, w.still = nil, play(w, self.clips.howl, { fade = 0.5 })
                emit("pack_howl", { pack = self, who = w.e })
            end
        end
        if not w.f:ready() then
            if w.does ~= "attack" then w.speed = 0 end
        elseif w.still and w.still > 0 and self.mood == "roam" then
            w.still -= dt
            beast.halt(w, dt)
        elseif self.mood == "flee" or w.f.hp < w.f.max_hp * self.brave then
            local from = if prey then prey.pos else self.home
            self:steer(w, w.e.pos + dir_of(yaw_to(from, w.e.pos) + w.bias * 25) * 12, self.run, dt)
        elseif not prey then
            self:wander(w, dt)
        elseif self.fleeing > 0.6 and w.does ~= "attack" then
            self:chase(w, i, dt)
        else
            if w.does == "roam" then change(w, "stalk") end
            self:fight(w, dt)
        end
    end
end

function M.update(dt)
    for _, p in M.list do
        p:update(dt)
    end
end

-- Treffer und Tod
local function member(f)
    for _, p in M.list do
        for _, w in p.all do
            if w.f == f then return w, p end
        end
    end
    return nil
end
on("stagger", function(ev)
    local w, p = member(ev.f)
    if w and not ev.f:dead() then
        w.f:action("taumeln", p.clips.hurt, { fade = 0.06 })
        change(w, "back")
    end
end)
on("death", function(ev)
    local w, p = member(ev.f)
    if w and w.e.alive then
        w.e.vel, w.e.solid, w.e.hurtable = v3(), false, false
        w.e:look(nil)
        play(w, p.clips.die, { fade = 0.12, hold = true })
    end
end)

return M
