-- skald/topdown: wer in einer Szene von oben läuft, ausweicht und zuschlägt.
--   local hero = require("skald/topdown").new(world:find("hero"), { speed = 5 })
--   function tick(dt) hero:step(dt) end
-- Bilder heißen nach der Blickrichtung: run_down, run_up, run_side. Ohne diese genügt run.
local players = require("skald/who")
local topdown = {}

topdown.defaults = {
    speed = 5, -- m/s
    accel = 45,
    brake = 55,
    ways = 0, -- 8 oder 4: nur in diese Richtungen, 0 = in alle
    -- Rolle, roll_speed = 0 schaltet sie ab
    roll_speed = 11,
    roll_time = 0.22,
    roll_wait = 0.35,
    safe = 0.2, -- s, in denen hero.safe gilt
    squash = 1,
    clips = true,
}
topdown.clips = { idle = { "idle" }, run = { "run", "walk", "idle" }, roll = { "roll", "dash", "run", "idle" } }

local Hero = {}
Hero.__index = Hero
-- Was zwischen zwei Schritten zählt, für net.keep
Hero.kept = { "state", "dir", "way", "t", "safe" }

function topdown.new(who, set)
    local all = table.clone(topdown.defaults)
    for k, v in set or {} do
        if all[k] == nil then error(`skald/topdown: '{k}' does not exist, see skald docs 2d`, 2) end
        all[k] = v
    end
    local hero = setmetatable({
        who = who,
        set = all,
        state = "idle", -- idle, run, roll
        dir = v2(0, -1), -- wohin er schaut
        t = { roll = 0, wait = 0, safe = 0, busy = 0 },
        safe = false, -- gerade nicht zu treffen
        listeners = {},
    }, Hero)
    players.movers[who] = hero
    return hero
end

-- Es gibt: roll
function Hero:on(name, f) table.insert(self.listeners, { name, f }) end
function Hero:tell(name, value)
    for _, l in self.listeners do
        if l[1] == name then l[2](value) end
    end
end
-- `from`: ein einzelnes Gerät, zum Beispiel p.input aus skald/players
function topdown.input(from)
    local i = from or input
    return { x = i.x, y = i.y, roll = i:pressed("dodge") }
end

-- Für Schläge: So lange läuft er nicht, `clip` bleibt stehen
function Hero:hold(secs, clip)
    self.t.busy = secs
    if clip and self.who.alive then self:play({ clip }, 1, true) end
end

local function snap(v, ways)
    if ways == 0 or vector.magnitude(v) == 0 then return v end
    local step = math.pi * 2 / ways
    local a = math.round(math.atan2(v.y, v.x) / step) * step
    return v2(math.cos(a), math.sin(a)) * vector.magnitude(v)
end

function Hero:step(dt, want)
    local who, set, t = self.who, self.set, self.t
    if not who.alive then return end
    want = want or topdown.input()
    for k in t do
        t[k] = math.max(t[k] - dt, 0)
    end
    local way = v2(want.x or 0, want.y or 0)
    local long = vector.magnitude(way)
    way = if long < 0.2 then v2(0, 0) else snap(way / math.max(long, 1), set.ways)
    self.safe = t.safe > 0
    if t.roll > 0 then
        who.vel = self.way * set.roll_speed
        return self:show()
    end
    if want.roll and t.wait == 0 and t.busy == 0 and set.roll_speed > 0 then
        self.way = if long > 0.2 then vector.normalize(way) else self.dir
        self.dir, self.state = self.way, "roll"
        t.roll, t.wait, t.safe = set.roll_time, set.roll_time + set.roll_wait, set.safe
        self.safe = true
        who.vel = self.way * set.roll_speed
        if set.squash > 0 then who:squash(1.2, 0.8) end
        self:tell("roll", self.way)
        return self:show()
    end
    if t.busy > 0 then way = v2(0, 0) end
    local vel = who.vel
    local to = way * set.speed
    local rate = (if vector.magnitude(way) > 0 then set.accel else set.brake) * dt
    local by = to - vel
    local far = vector.magnitude(by)
    who.vel = if far <= rate then to else vel + by / far * rate
    if vector.magnitude(way) > 0 then self.dir = vector.normalize(way) end
    self.state = if vector.magnitude(who.vel) > 0.3 then "run" else "idle"
    if t.busy == 0 then self:show() end
end

-- Blick in vier Richtungen: "down", "up" oder "side"
function Hero:side()
    if math.abs(self.dir.x) >= math.abs(self.dir.y) - 0.01 then return "side" end
    return if self.dir.y > 0 then "up" else "down"
end
function Hero:play(names, speed, again)
    local who, side = self.who, self:side()
    if math.abs(self.dir.x) > 0.01 then who.flip = self.dir.x < 0 and side == "side" end
    for _, n in names do
        for _, clip in { `{n}_{side}`, n } do
            if who:has_clip(clip) then return who:play(clip, { speed = speed, again = again }) end
        end
    end
    return 0
end
function Hero:show()
    if not self.set.clips then return end
    local k = vector.magnitude(self.who.vel) / self.set.speed
    self:play(topdown.clips[self.state], if self.state == "run" then clamp(k, 0.4, 1.4) else 1)
end

return topdown
