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
}

local Hero = {}
Hero.__index = Hero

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
    local free = { coyote = 0, buffer = 0, lock = 0, grip = 0, drop = 0, dash = 0, wall_time = 0, dash_wait = 0, landing = 0 }
    return setmetatable({
        who = who,
        set = all,
        state = "fall", -- idle, run, rise, fall, slide, dash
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

-- Was der Spieler will. Ein Bot oder ein Gegner gibt dieselbe Tabelle selbst
function platformer.input()
    return {
        x = input.x,
        y = input.y,
        jump = input:pressed("jump"),
        hold = input:down("jump"),
        dash = input:pressed("dodge"),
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

-- Rutschen, solange er gegen die Wand drückt
function Hero:walls(x, vx, vy, ground, dt)
    local set, t = self.set, self.t
    local wall = self.who.wall
    local was = self.side
    if not set.wall or ground or vy > 0.5 then
        self.side = 0
        if wall ~= 0 and set.wall and not ground then t.wall_time, self.last = set.wall_coyote, wall end
        return vx, vy
    end
    if wall ~= 0 and x * wall > 0 then
        self.side, t.grip = wall, set.grip
    elseif self.side ~= 0 and t.grip == 0 then
        self.side = 0
    end
    if self.side == 0 then return vx, vy end
    -- Nur wo wirklich noch eine Wand ist
    local size = self.who.size
    local mid = self.who.pos + v2(0, size.y * 0.5)
    if not world:ray(mid, v2(self.side, 0), size.x * 0.5 + 0.12, self.who) then
        self.side = 0
        return vx, vy
    end
    if was == 0 then self:tell("slide", self.side) end
    self.face = self.side
    t.wall_time, self.last = set.wall_coyote, self.side
    return self.side * 0.5, math.max(vy, -set.slide)
end

function Hero:jumping(want, vx, vy)
    local set, t = self.set, self.t
    if self.held and vy > 0 and not want.hold then
        vy, self.held = vy * set.low, false
    end
    if t.buffer == 0 then return vx, vy end
    local how
    if t.coyote > 0 then
        vy, how = self:jump_speed(set.height), "jump"
    elseif t.wall_time > 0 and set.wall then
        vx, vy, how = -self.last * set.kick, self:jump_speed(set.kick_height), "wall_jump"
        t.lock, self.face, self.side = set.kick_lock, -self.last, 0
    elseif self.left > 0 then
        vy, how = self:jump_speed(set.air_height), "air_jump"
        self.left -= 1
    else
        return vx, vy
    end
    t.buffer, t.coyote, t.wall_time = 0, 0, 0
    self.held = true
    self.who.on_ground = false
    -- Wer die Taste schon wieder losgelassen hat, springt niedrig
    if not want.hold then
        vy, self.held = vy * math.sqrt(set.low), false
    end
    self:squash(0.72, 1.28)
    self:tell(how, vy)
    return vx, vy
end

-- Schwere je nach Lage: oben kurz schweben, danach zügig hinunter
function Hero:weight(want, vy, ground)
    local set = self.set
    local k = 1
    if self.side ~= 0 then
        k = 0.4
    elseif not ground and math.abs(vy) < set.hang_speed and want.hold then
        k = set.hang
    elseif vy < 0 then
        k = if (want.y or 0) < -0.6 then set.fast_fall else set.fall
    end
    self.who.gravity = k
end

function Hero:dash(x, y)
    local set = self.set
    local way = v2(if x == 0 then 0 else math.sign(x), if set.dash_ways > 2 and math.abs(y) > 0.4 then math.sign(y) else 0)
    if vector.magnitude(way) == 0 then way = v2(self.face, 0) end
    if way.x ~= 0 then self.face = way.x end
    self.way = vector.normalize(way)
    self.dashes -= 1
    self.state, self.t.dash = "dash", set.dash_time
    self.who.gravity, self.who.vel = 0, self.way * set.dash_speed
    self.who.on_ground = false
    self:squash(1.3, 0.75)
    self:tell("dash", self.way)
end
function Hero:dashing(vx, vy, want)
    local set, t = self.set, self.t
    -- Aus dem Stoß springen nimmt das Tempo mit
    if t.buffer > 0 and t.coyote > 0 then
        self.who.gravity, self.state = 1, "rise"
        local nx, ny = self:jumping(want, vx, vy)
        self.who.vel, t.dash_wait = v2(nx, ny), set.dash_wait
        return
    end
    if t.dash > 0 then
        self.who.vel = self.way * set.dash_speed
        return
    end
    self.who.vel = self.way * set.dash_speed * set.dash_end
    self.who.gravity, self.state, t.dash_wait = 1, "fall", set.dash_wait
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
