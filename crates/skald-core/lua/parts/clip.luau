-- Spielt ab, wie sich ein Ding in einem anderen Programm bewegt hat: Tür, Rad, Kran. `skald import --scene` schreibt
-- die Dateien dafür nach clips/. Alle Lagen darin zählen vom Platz des Dings aus, in seinen Achsen.
-- Eine Figur braucht keine Datei: Bei ihr ist `clip` eine Animation aus anims/.
local P = require("skald/parts")
local who = require("skald/who")
local Clip = {
    keys = {
        file = "", track = "", clip = "", play = "loop", speed = 1, start = 0, wait = false, use = "",
        near = 0, needs = {}, any = false,
    },
}
local files = {} -- Datei → Ding → seine Bewegungen

local function tracks(p, file, thing)
    local all = files[file]
    if not all then
        all = {}
        for _, t in data(file).track or {} do
            all[t.thing] = all[t.thing] or {}
            table.insert(all[t.thing], t)
        end
        files[file] = all
    end
    if not all[thing] then error(`{p.where}: {file}.toml has no track for '{thing}'`, 0) end
    return all[thing]
end
-- Zeile davor und Anteil auf dem Weg zur nächsten. `n`: Zahlen je Zeile, die erste ist die Zeit
local function seek(l, n, t)
    local a, b = 0, #l // n - 1
    if t >= l[b * n + 1] then return b * n, b * n, 0 end
    while b - a > 1 do
        local m = (a + b) // 2
        if l[m * n + 1] <= t then a = m else b = m end
    end
    local t0, t1 = l[a * n + 1], l[b * n + 1]
    return a * n, b * n, clamp((t - t0) / math.max(t1 - t0, 1e-6), 0, 1)
end
-- Drehungen sind vier Zahlen x, y, z, w
local function mul(ax, ay, az, aw, bx, by, bz, bw)
    return aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz
end
local function turned(q, v)
    local u = v3(q[1], q[2], q[3])
    return v + 2 * vector.cross(u, vector.cross(u, v) + v * q[4])
end
local function slerp(l, a, b, k)
    local ax, ay, az, aw = l[a + 2], l[a + 3], l[a + 4], l[a + 5]
    local bx, by, bz, bw = l[b + 2], l[b + 3], l[b + 4], l[b + 5]
    local d = ax * bx + ay * by + az * bz + aw * bw
    local s = if d < 0 then -1 else 1
    local i, j = 1 - k, k * s
    if d * s < 0.9995 then
        local w = math.acos(d * s)
        i, j = math.sin((1 - k) * w) / math.sin(w), math.sin(k * w) / math.sin(w) * s
    end
    return ax * i + bx * j, ay * i + by * j, az * i + bz * j, aw * i + bw * j
end
-- Wie ein Ding gerade steht, aus seinen Achsen
local function stand(e)
    local x, y, z = e.right, e.up, -e.forward
    local w = math.sqrt(math.max(1 + x.x + y.y + z.z, 0)) / 2
    local a = math.sqrt(math.max(1 + x.x - y.y - z.z, 0)) / 2
    local b = math.sqrt(math.max(1 - x.x + y.y - z.z, 0)) / 2
    local c = math.sqrt(math.max(1 - x.x - y.y + z.z, 0)) / 2
    -- Das Vorzeichen richtet sich nach dem größten der vier
    local most = math.max(w, a, b, c)
    if most == w then return { (y.z - z.y) / 4 / w, (z.x - x.z) / 4 / w, (x.y - y.x) / 4 / w, w } end
    if most == a then return { a, (x.y + y.x) / 4 / a, (z.x + x.z) / 4 / a, (y.z - z.y) / 4 / a } end
    if most == b then return { (x.y + y.x) / 4 / b, b, (y.z + z.y) / 4 / b, (z.x - x.z) / 4 / b } end
    return { (z.x + x.z) / 4 / c, (y.z + z.y) / 4 / c, c, (x.y - y.x) / 4 / c }
end

function Clip.new(e, o, p)
    if o.play ~= "loop" and o.play ~= "once" then error(`{p.where}.play is "loop" or "once"`, 0) end
    if o.use ~= "" then
        P.add(e, "use", { text = o.use, run = function() p:toggle() end })
    end
    local waits = o.wait or o.use ~= "" or o.near > 0 or #o.needs > 0
    if o.file == "" then
        if o.clip == "" then error(`{p.where} needs a 'file', or for a character a 'clip'`, 0) end
        return { figure = true, on = not waits, was = false, t = 0, now = { clip = o.clip } }
    end
    local all = tracks(p, o.file, if o.track ~= "" then o.track else e.name)
    return { all = all, now = Clip.find(p, all, o.clip), q = stand(e), size = e.scale, t = o.start, on = not waits }
end
function Clip.find(p, all, name)
    if name == "" then return all[1] end
    local names = {}
    for _, t in all do
        if t.clip == name then return t end
        table.insert(names, t.clip)
    end
    error(`{p.where} has no clip '{name}'. It has: {table.concat(names, ", ")}`, 0)
end
function Clip:set(on) self.on = on end
function Clip:toggle() self.on = not self.on end
-- Von vorne, oder eine andere Bewegung desselben Dings
function Clip:play(name)
    if self.figure then
        self.now, self.on, self.was = { clip = name or self.now.clip }, true, false
        return
    end
    if name then self.now = Clip.find(self, self.all, name) end
    self.t, self.on, self.shown = 0, true, nil
end
function Clip:place()
    local c, t, q = self.now, self.t, self.q
    self.shown = t
    if c.pos then
        local a, b, k = seek(c.pos, 4, t)
        local l = c.pos
        local from, to = v3(l[a + 2], l[a + 3], l[a + 4]), v3(l[b + 2], l[b + 3], l[b + 4])
        self.e.pos = self.home + turned(q, from + (to - from) * k)
    end
    if c.turn then
        local a, b, k = seek(c.turn, 5, t)
        self.e:turn_to(mul(q[1], q[2], q[3], q[4], slerp(c.turn, a, b, k)))
    end
    if c.size then
        local a, b, k = seek(c.size, 2, t)
        self.e.scale = self.size * lerp(c.size[a + 2], c.size[b + 2], k)
    end
end
-- Was sich wiederholt, läuft weiter, alles andere bleibt am Ende stehen
function Clip:act()
    if self.on == self.was then return end
    self.was = self.on
    if self.on then
        self.e:play(self.now.clip, { fade = 0.3, speed = self.o.speed, start = self.o.start, hold = true })
    else
        self.e:stop(0.3)
    end
end
function Clip:tick(dt)
    local o, secs = self.o, self.now.secs
    if #o.needs > 0 then
        self.on = P.ready(self)
    elseif o.near > 0 then
        local _, far = who.near(self.home)
        self.on = far < o.near + (if self.on then 0.4 else 0)
    end
    if self.figure then return self:act() end
    if o.play == "loop" then
        if self.on and secs > 0 then self.t = (self.t + dt * o.speed) % secs end
    else
        -- Hin, wenn es an ist, sonst zurück
        local before = self.t
        self.t = clamp(before + (if self.on then dt else -dt) * o.speed, 0, secs)
        if self.t ~= before and (self.t == secs or self.t == 0) then
            emit("clip_done", { who = self.e, clip = self.now.clip, on = self.on })
        end
    end
    -- Wer wartet, bleibt stehen, wo er in der Szene steht
    if self.t ~= self.shown and (self.on or self.shown) then self:place() end
end
function Clip:state()
    if self.figure then return { on = self.on, clip = self.now.clip } end
    return { t = self.t, on = self.on, clip = self.now.clip, q = self.q, size = self.size, shown = self.shown ~= nil }
end
function Clip:restore(s)
    if self.figure then
        self.on, self.now = s.on, { clip = s.clip }
        return
    end
    self.now, self.q, self.size = Clip.find(self, self.all, s.clip), s.q, s.size
    self.t, self.on = s.t, s.on
    if s.shown then self:place() end
end
return Clip
