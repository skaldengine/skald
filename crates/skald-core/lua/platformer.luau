-- skald/platformer: wer in einer 2D-Szene läuft, springt, an Wänden rutscht und durch die Luft stößt.
--   local hero = require("skald/platformer").new(world:find("hero"), { speed = 8 })
--   function tick(dt) hero:step(dt) end
-- Jede Zahl unten lässt sich ändern, beim Anlegen oder später: hero.set.speed = 10. docs/en/2d.md erklärt sie.
local platformer = {}

platformer.defaults = {
    -- Laufen
    speed = 7, -- m/s
    accel = 70, -- bis dahin, m/s²
    brake = 85, -- ohne Taste
    turn = 130, -- in die Gegenrichtung
    air_accel = 48,
    air_brake = 26,
    -- Springen
    height = 2.7, -- so hoch, wenn die Taste gehalten wird
    low = 0.45, -- wer früher loslässt, behält diesen Anteil des Tempos
    coyote = 0.1, -- so lange nach der Kante geht es noch
    buffer = 0.12, -- so lange vor der Landung zählt der Druck schon
    hang = 0.55, -- Schwere ganz oben, solange die Taste gehalten wird
    hang_speed = 1.6, -- m/s, unter denen das gilt
    fall = 1.35, -- Schwere beim Fallen
    fast_fall = 1.9, -- dazu mit der Taste nach unten
    max_fall = 17,
    jumps = 1, -- 2: noch einmal in der Luft
    air_height = 2.1, -- Höhe dieser Sprünge
    -- Wand, wall = false schaltet alles davon ab
    wall = true,
    slide = 2.4, -- m/s abwärts
    grip = 0.09, -- s, die er noch haftet, wenn die Richtung weg zeigt
    kick = 7.5, -- m/s von der Wand weg
    kick_height = 2.4,
    kick_lock = 0.14, -- s ohne Einfluss danach
    wall_coyote = 0.08,
    -- Stoß, dashes = 0 schaltet ihn ab
    dashes = 1, -- so viele, bis er wieder Boden berührt
    dash_speed = 19,
    dash_time = 0.15,
    dash_end = 0.45, -- Anteil des Tempos danach
    dash_wait = 0.12,
    dash_ways = 8, -- 2: nur waagerecht
    -- In einem [[pool]], swim = false: Er läuft am Grund weiter
    swim = true,
    swim_speed = 5,
    swim_accel = 22,
    stroke = 7.5, -- m/s nach oben mit der Sprungtaste
    sink = 2.2, -- m/s, die er von selbst sinkt
    -- Aussehen
    squash = 1, -- wie stark er sich beim Springen und Landen verformt, 0 = gar nicht
    hard = 9, -- m/s, ab denen das Landen `land` abspielt
    clips = true,
}
-- Bewegungen des Bildes. Fehlt eine, gilt die nächste dahinter
platformer.clips = {
    idle = { "idle" },
    run = { "run", "walk", "idle" },
    rise = { "jump", "idle" },
    fall = { "fall", "jump", "idle" },
    land = { "land" },
    slide = { "wall", "fall", "jump", "idle" },
    dash = { "dash", "jump", "run", "idle" },
    swim = { "swim", "fall", "jump", "idle" },
}

local Hero = {}
Hero.__index = Hero
-- Was zwischen zwei Schritten zählt, für net.keep
Hero.kept = { "state", "face", "t", "left", "dashes", "held", "side", "last", "way", "fell" }
require("skald/platformer/leap")(Hero)

local function check(set, all, what)
    for k in set do
        if all[k] == nil then
            local known = {}
            for n in all do
                table.insert(known, n)
            end
            table.sort(known)
            error(`{what}: '{k}' does not exist. Known: {table.concat(known, ", ")}`, 3)
        end
    end
end

-- `who`: Ding mit body = { kind = "mover" }. `set`: was anders sein soll als in platformer.defaults
function platformer.new(who, set)
    set = set or {}
    check(set, platformer.defaults, "skald/platformer")
    local all = table.clone(platformer.defaults)
    for k, v in set do
        all[k] = v
    end
    local free = {}
    for _, n in { "coyote", "buffer", "lock", "grip", "drop", "dash", "wall_time", "dash_wait", "landing" } do
        free[n] = 0
    end
    return setmetatable({
        who = who,
        set = all,
        state = "fall", -- idle, run, rise, fall, slide, dash, swim
        face = if who.flip then -1 else 1,
        t = free,
        left = 0, -- Sprünge in der Luft, die noch gehen
        dashes = 0,
        held = false, -- steigt, weil die Taste gehalten wird
        side = 0, -- an dieser Wand rutscht er, −1 links
        listeners = {},
    }, Hero)
end

-- Bescheid geben: hero:on("jump", function(what) … end). Es gibt jump, air_jump, wall_jump, dash, land, slide
function Hero:on(name, f) table.insert(self.listeners, { name, f }) end
function Hero:tell(name, value)
    for _, l in self.listeners do
        if l[1] == name then l[2](value) end
    end
end

-- Was der Spieler will. Ein Bot oder ein Gegner gibt dieselbe Tabelle selbst.
-- `from`: ein einzelnes Gerät, zum Beispiel p.input aus skald/players
function platformer.input(from)
    local i = from or input
    return {
        x = i.x,
        y = i.y,
        jump = i:pressed("jump"),
        hold = i:down("jump"),
        dash = i:pressed("dodge"),
    }
end

local function toward(a, b, by)
    if a < b then return math.min(a + by, b) end
    return math.max(a - by, b)
end
function Hero:jump_speed(height) return math.sqrt(2 * canvas.gravity * height) end
function Hero:squash(x, y)
    local k = self.set.squash
    if k > 0 then self.who:squash(1 + (x - 1) * k, 1 + (y - 1) * k) end
end

function Hero:step(dt, want)
    local who, set, t = self.who, self.set, self.t
    if not who.alive then return end
    want = want or platformer.input()
    local x = if math.abs(want.x or 0) < 0.25 then 0 else want.x
    for k in t do
        t[k] = math.max(t[k] - dt, 0)
    end
    if want.jump then t.buffer = set.buffer end
    local vel = who.vel
    local vx, vy = vel.x, vel.y
    local ground = who.grounded
    if ground then
        if self.state == "fall" or self.state == "slide" or self.state == "rise" and vy <= 0 then
            self:land(self.fell or 0)
            if not who.alive then return end
        end
        t.coyote, self.left = set.coyote, set.jumps - 1
        if self.state ~= "dash" then self.dashes = set.dashes end
    end
    self.fell = -vy
    -- Nach unten und springen: durch einen dünnen Boden fallen
    if ground and who.thin and (want.y or 0) < -0.6 and want.jump then t.drop, t.buffer = 0.18, 0 end
    who.drop = t.drop > 0
    if self.state == "dash" then
        self:dashing(vx, vy, want)
        return self:show(dt, x)
    end
    if want.dash and set.dashes > 0 and self.dashes > 0 and t.dash_wait == 0 then
        self:dash(x, want.y or 0)
        return self:show(dt, x)
    end
    if set.swim and who.water > 0.55 and not (ground and x ~= 0 and who.water < 0.8) then
        self:swimming(want, x, vx, vy, dt)
        return self:show(dt, x)
    end
    -- Waagerecht
    if t.lock == 0 then
        local rate = if x == 0
            then if ground then set.brake else set.air_brake
            elseif x * vx < 0 and ground then set.turn
            else if ground then set.accel else set.air_accel
        -- Wer schneller ist als er laufen kann, wird in der Luft nicht gebremst
        local keep = not ground and x * vx > 0 and math.abs(vx) > set.speed
        if not keep then vx = toward(vx, x * set.speed, rate * dt) end
        if x ~= 0 then self.face = if x > 0 then 1 else -1 end
    end
    vx, vy = self:walls(x, vx, vy, ground, dt)
    vx, vy = self:jumping(want, vx, vy)
    who.vel = v2(vx, math.max(vy, -set.max_fall))
    self:weight(want, vy, ground)
    if self.side ~= 0 then
        self.state = "slide"
    elseif who.grounded and vy <= 0.01 then
        self.state = if math.abs(vx) > 0.4 then "run" else "idle"
    else
        self.state = if vy > 0 then "rise" else "fall"
    end
    self:show(dt, x)
end

function Hero:land(speed)
    local k = clamp(speed / 14, 0, 1)
    self:squash(1 + 0.32 * k, 1 - 0.3 * k)
    if speed > self.set.hard then self.t.landing = 0.16 end
    if speed > 1 then self:tell("land", speed) end
end

-- Bild: Blickrichtung und Bewegung
function Hero:show(_, x)
    local who = self.who
    who.flip = self.face < 0
    if not self.set.clips then return end
    local name = self.state
    if name == "idle" and self.t.landing > 0 then name = "land" end
    for _, clip in platformer.clips[name] do
        if who:has_clip(clip) then
            local speed = if name == "run" then clamp(math.abs(who.vel.x) / self.set.speed, 0.4, 1.4) else 1
            return who:play(clip, { speed = speed })
        end
    end
end

return platformer
