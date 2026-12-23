-- skald/platformer/leap: was skald/platformer in der Luft und im Wasser kann: Wandrutschen, Sprünge, Stoß, Schwimmen.
local function toward(a, b, by)
    if a < b then return math.min(a + by, b) end
    return math.max(a - by, b)
end

return function(Hero)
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

    -- Schwimmen: in alle Richtungen, mit der Sprungtaste ein kräftiger Zug nach oben
    function Hero:swimming(want, x, vx, vy, dt)
        local set, t = self.set, self.t
        local y = if math.abs(want.y or 0) < 0.25 then 0 else want.y
        self.who.gravity, self.side, self.state = 0, 0, "swim"
        self.left, self.dashes, self.held = set.jumps - 1, set.dashes, false
        if x ~= 0 then self.face = if x > 0 then 1 else -1 end
        vx = toward(vx, x * set.swim_speed, set.swim_accel * dt)
        -- Wer hineinspringt, wird schneller langsam
        local rate = if vy < -set.sink then set.swim_accel * 2 else set.swim_accel
        vy = toward(vy, if y == 0 then -set.sink else y * set.swim_speed, rate * dt)
        if t.buffer > 0 then
            t.buffer = 0
            -- Dicht unter der Oberfläche wird daraus ein Sprung ans Ufer
            local out = self.who.water < 0.95
            vy = if out then self:jump_speed(set.height * 0.8) else set.stroke
            self.held = out
            self:tell(if out then "jump" else "stroke", vy)
            self:squash(0.8, 1.2)
        end
        self.who.vel = v2(vx, vy)
    end

    function Hero:dash(x, y)
        local set = self.set
        local up = if set.dash_ways > 2 and math.abs(y) > 0.4 then math.sign(y) else 0
        local way = v2(if x == 0 then 0 else math.sign(x), up)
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
end
