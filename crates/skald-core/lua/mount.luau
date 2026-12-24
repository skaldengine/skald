-- Reittiere: aufsitzen, reiten mit Schwung, springen, schwimmen, fliegen, aus dem Sattel kämpfen, abgeworfen werden,
-- und ein Tier, das folgt und auf Ruf kommt. Beschreibung in docs/en/riding.md
--   local horse = require("skald/mount").new(world:find("horse"))
--   function tick(dt)
--       if input:pressed("use") then horse:use(hero) end
--       horse:control(input, dt)
--   end
local gait, sky = require("skald/mount/gait"), require("skald/mount/sky")
local nerve, follow = require("skald/mount/nerve"), require("skald/mount/follow")
local sense = require("skald/mount/look")
local M = { list = {} }
local Mount = {}
Mount.__index = Mount

local OPTIONS = {
    -- Boden: m/s, Grad je Sekunde, m/s², Meter
    walk = 1.6, trot = 3.7, canter = 6.6, gallop = 11.5, swim = 1.7, turn = 130, agile = 10, push = 3.4, brake = 6.5,
    high = 1.2, leap = 5, drop = 1.3, wade = 0.9, long = 1.2, auto = true, wind = 26, rest = 12,
    -- Luft: Gleiten, Flug, schnell, Grad nach oben und unten. `length` und `wave` für freie Körper
    glide = 11, air = 17, dash = 27, climb = 36, dive = 42, length = 45, wave = 1.4,
    -- Ohne Reiter: Abstand beim Folgen, ab wann es von anderswo auftaucht und wie nah, Umkreis beim Grasen
    gap = 4, far = 70, near = 26, roam = 9, idles = { "graze" },
    -- Reiter
    reach = 2.8, on = 1.7, off = 1.3, steer = "camera", trust = 0.6, throws = true, crash = 7, charge = 0.8,
    trample = false, hoof = false, keys = {},
}

-- Nur wer entscheidet, führt ein Tier ohne Reiter, und eine Wiederholung meldet nichts ein zweites Mal
local online, net = pcall(_net)
local function client() return online and not net.server end

function M.new(e, o)
    if not e or e.height == 0 then error("skald/mount.new needs an animal, see riding.md", 2) end
    if not e.saddle then error(`skald/mount: '{e.name}' has no saddle. Add [beast.seat] to its character file`, 2) end
    local all = table.clone(OPTIONS)
    for k, v in o or {} do
        if OPTIONS[k] == nil then error(`skald/mount has no option '{k}', see riding.md`, 2) end
        all[k] = v
    end
    if all.steer ~= "camera" and all.steer ~= "reins" then
        error(`skald/mount: steer = "{all.steer}" is not known, use "camera" or "reins"`, 2)
    end
    -- Maße gelten bei Größe 1
    for _, k in { "high", "drop", "wade", "long" } do
        all[k] *= e.scale
    end
    local h = setmetatable({
        e = e,
        o = all,
        -- Was das Reiten sich merkt, nur Zahlen und Vektoren: für net.keep
        s = { speed = 0, bend = 0, hop = 0, air = 0, hold = 0, wind = 1, stuck = 0, nose = 0, sky = false },
        mode = "stay",
        trust = all.trust,
        fear = 0,
        bolt = 0,
        wild = 0,
        idle = rand(3, 8),
        best = math.huge,
        lost = 0,
        quiet = 0,
        home = e.pos,
        hit = {},
        clips = {},
        -- Weder Beine noch Gangart: ein freier Körper, der seiner Linie folgt
        free = e.pace == nil,
    }, Mount)
    local old = world.restored and store._mounts and store._mounts[e.name]
    if old then
        h.trust, h.s.wind, h.mode = old.trust, old.wind, old.mode
        h.who = old.who and world:find(old.who)
    end
    if h.free then sky.start(h) end
    for i = #M.list, 1, -1 do
        if not M.list[i].e.alive or M.list[i].e == e then table.remove(M.list, i) end
    end
    table.insert(M.list, h)
    return h
end
-- Das Reittier zu einem Tier oder zu dem, der darauf sitzt
function M.of(e)
    if not e then return nil end
    for _, h in M.list do
        if h.e == e or h.e.alive and h.e.rider == e then return h end
    end
    return nil
end
-- Das nächste, auf das `who` jetzt steigen könnte
function M.near(who)
    local best, far = nil, math.huge
    for _, h in M.list do
        local d = if h.e.alive and not h.down and not h.e.rider then h:distance(who.pos) else math.huge
        if d < h.o.reach + h.e.radius and d < far then
            best, far = h, d
        end
    end
    return best
end
function M.clear() M.list = {} end

function Mount:tell(what, more)
    if online and net.again then return end
    local ev = more or {}
    ev.mount, ev.who, ev.what = self, self.e, what
    ev.rider = ev.rider or self.e.rider
    emit("ride", ev)
end
-- Eine Animation zeigen, wenn es sie hat. Gibt ihre Dauer zurück
function Mount:show(clip)
    if self.free then return nil end
    if self.clips[clip] == nil then self.clips[clip] = (pcall(self.e.events, self.e, clip)) end
    return if self.clips[clip] then self.e:play(clip, { fade = 0.15 }) else nil
end
function Mount:rider() return self.e.rider end
function Mount:distance(p)
    return dist(if self.free then self.e.saddle else self.e.pos, p)
end
function Mount:breathe(hard, dt) gait.breathe(self, hard, dt) end
function Mount:rear() nerve.rear(self) end
function Mount:crash(speed) nerve.crash(self, speed) end
function Mount:scare(k, from) nerve.scare(self, k or 1, from) end
function Mount:calm(k) nerve.calm(self, k) end
function Mount:throw(o) return nerve.throw(self, o) end
function Mount:strike(f, a) return nerve.strike(self, f, a) end

function Mount:call(who) follow.go(self, "come", who) end
function Mount:follow(who) follow.go(self, "follow", who) end
function Mount:stay() follow.go(self, "stay") end
function Mount:graze() follow.go(self, "free") end

-- Aufsitzen, gleich mit `secs = 0`
function Mount:board(who, secs)
    if self.down or not self.e.alive or self.e.rider then return false end
    who.vel = v3()
    if self.e.clip then self.e:stop(0.3) end
    who:mount(self.e, secs or self.o.on)
    follow.go(self, "stay")
    self.s.hold, self.halts = 0, false
    return true
end
-- Absitzen, auf der Seite, auf der Platz ist. Vorher hält es an. false: hier nicht
function Mount:leave(secs)
    local r, e = self.e.rider, self.e
    if not r or r.seated < 1 then return false end
    if (e.flying or self.free) and sky.low(self) > e.height + 2.5 then return false end
    self.halts = self.s.speed > self.o.walk * 1.2
    if self.halts then return true end
    local right = vector.cross(dir_of(r.yaw), UP)
    local from, wide = r.pos + UP * r.height * 0.6, e.radius + 0.9
    local blocked = world:ray(from, right * -1, wide)
    r:dismount(secs or self.o.off, if blocked and not world:ray(from, right, wide) then "right" else "left")
    return true
end
-- Ein Knopf für beides. Gibt "on", "off" oder nil zurück
function Mount:use(who)
    if self.e.rider == who then return if self:leave() then "off" else nil end
    if who.mounted or who.down or self:distance(who.pos) > self.o.reach + self.e.radius then return nil end
    return if self:board(who) then "on" else nil
end

-- Lenken: way = Richtung in der Welt, Länge 0 bis 1. c = { sprint, walk, jump, up, down, rein }
function Mount:go(way, dt, c)
    local e, s = self.e, self.s
    self.quiet = 0
    if dt <= 0 or not e.alive or self.down then return end
    c = c or {}
    local r = e.rider
    if self.wild > 0 or e.down or r and r.seated < 1 then
        -- Beim Aufsteigen hält es still
        way, c = v3(), {}
        if self.wild > 0 and not s.sky and not self.free then
            e.vel, s.speed = v3(), 0
            return
        end
    end
    if self.halts then
        way, c = v3(), {}
        if s.speed <= self.o.walk * 1.2 then self:leave() end
    end
    local away = nerve.bolting(self, dt)
    if away then way, c = away, { sprint = true } end
    if self.free then
        sky.go(self, way, dt, c)
        return
    end
    if s.sky and not e.flying then
        s.sky, s.nose = false, 0
        s.speed = math.min(s.speed, self.o.gallop)
        self:tell("landed")
    elseif e.flying then
        s.sky = true -- der Server hat es abheben sehen, hier war es noch am Boden
    end
    if not s.sky and c.jump and e.winged and (s.speed > self.o.trot * 0.9 or not e.grounded) then sky.off(self) end
    if s.sky then sky.go(self, way, dt, c) else gait.go(self, way, dt, c) end
end

local known = {}
local function has(name)
    if not name then return false end
    if known[name] == nil then known[name] = (pcall(input.down, input, name)) end
    return known[name]
end
-- Mit den Geräten eines Spielers. `eye`: seine Kamera, ohne Angabe die erste, oder die Richtung seines Blicks in Grad:
-- h:control(p.input, dt, p.input.yaw) in net.move
function Mount:control(i, dt, eye)
    if not self.e.rider then return end
    local own = self.o.keys
    local function key(n) return own[n] or n end
    local function down(n) return has(n) and i:down(n) end
    local jump = key("jump")
    local c = {
        sprint = down(key("sprint")),
        walk = down(key("walk")),
        jump = has(jump) and i:pressed(jump),
        up = down(jump),
        down = down(own.down or if has("crouch") then "crouch" else "dodge"),
    }
    local flies = self.s.sky or self.free
    if self.o.steer == "reins" and not flies then
        c.rein = v3(i.x, i.y, 0)
        self:go(v3(), dt, c)
        return
    end
    local ahead
    if type(eye) == "number" then
        ahead = dir_of(eye)
    else
        local v = eye or cam
        ahead = flat(v.target - v.pos)
        ahead = if vector.magnitude(ahead) > 0.001 then vector.normalize(ahead) else v3(0, 0, -1)
    end
    self:go(ahead * i.y + vector.cross(ahead, UP) * i.x, dt, c)
end

function Mount:look(C, dt) sense.look(self, C, dt) end

local function housekeep(h, dt)
    local e, r = h.e, h.e.rider
    if r ~= h.had then
        if h.had and h.had.alive then
            nerve.hold(h.had, false)
            h:tell("off", { rider = h.had })
        end
        if r then
            nerve.hold(r, true)
            h:tell("on")
        end
        h.had = r
    end
    -- Nach dem Absitzen geht die Kamera zurück, auch wenn niemand mehr nach ihr fragt
    if h.view and not r then sense.look(h, h.view.of, dt) end
    if client() then return end
    if e.down then h.down = true elseif h.down and not h.dead then h.down = false end
    h.wild = math.max(h.wild - dt, 0)
    h.fear = math.max(h.fear - dt * 0.12, 0)
    nerve.rest(h)
    if h.down then return end
    if r then
        h.trust = math.min(h.trust + dt / 1800, 1)
        nerve.trample(h, dt)
        -- Hat niemand die Zügel genommen, läuft es aus
        h.quiet += 1
        if h.quiet > 8 then h:go(v3(), dt, {}) end
    elseif h.bolt > 0 or h.wild > 0 then
        h:go(v3(), dt, {})
    else
        gait.breathe(h, false, dt)
        follow.tick(h, dt)
    end
end
on_tick(function(dt)
    if dt <= 0 then return end
    for _, h in table.clone(M.list) do
        if h.e.alive then housekeep(h, dt) end
    end
end, -55)

on("step", function(ev)
    for _, h in M.list do
        if h.e == ev.who then sense.hoof(h, ev) end
    end
end)
nerve.listen(function(e)
    return M.of(e)
end)
on("saving", function()
    local all = {}
    for _, h in M.list do
        if h.e.alive and h.e.name ~= "" then
            local who = h.who and h.who.alive and h.who.name or nil
            all[h.e.name] = { trust = h.trust, wind = h.s.wind, mode = h.mode, who = who }
        end
    end
    store._mounts = all
end)

return M
