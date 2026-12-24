-- Klettern, springen, hangeln, schwimmen, tauchen und Seile mit wenigen Zeilen: Tasten, Ausdauer, Luft, Kamera, Gischt.
--   local traverse = require("skald/traverse")
--   local body = traverse.new(hero)
--   function tick(dt)
--       if not body:control(dt) then walk(dt) end
--       body:camera(nil, dt)
--   end
local camera = require("skald/camera")
local spray = require("skald/traverse/spray")
local T = {}

-- Ausdauer je Sekunde in jedem Zustand, solange sich etwas bewegt, und was ein Sprung daraus kostet
T.cost = { hang = 0.035, climb = 0.055, rope = 0.03, rappel = 0.015, ladder = 0.012, swim = 0.012, dive = 0.02 }
T.leap = 0.06
-- Kamera je Zustand: Abstand, Höhe, Seite, Öffnung
T.view = {
    foot = { 4.2, 1.45, 0.35, 52 },
    hang = { 4.4, 1.35, 0.25, 54 },
    climb = { 4.6, 1.30, 0.25, 54 },
    ladder = { 4.2, 1.35, 0.35, 54 },
    rope = { 5.6, 1.10, 0.0, 58 },
    rappel = { 5.0, 1.20, 0.45, 56 },
    swim = { 4.6, 1.30, 0.0, 55 },
    dive = { 4.4, 1.05, 0.0, 60 },
    squeeze = { 2.4, 1.50, 0.30, 54 },
}

-- Welche Eingabe wofür steht. Am Gamepad liegen "jump" und "use" auf derselben Taste, dort wirft "block" das Seil.
T.keys = { jump = "jump", drop = "dodge", fast = "sprint", rope = "use", rope_pad = "block" }

local Body = {}
Body.__index = Body
-- Was `net.keep` davon zurückdreht, wenn der Server sie berichtigt
Body.kept = { "stamina", "breath", "since", "leaps", "mode", "free" }

local all = {}

-- opts: climb, auto, swim, grab, jump wie bei hero:traverse, dazu stamina (Sekunden-Faktor, 0 = unendlich),
-- breath (Sekunden unter Wasser), rope (Figur des Wurfseils), hook (Reichweite), effects.
-- Für mehrere Leute: input (Gerät oder `p.input` eines Mitspielers), cam (dessen Kamera), pane (Nummer seines Bildes)
function T.new(e, opts)
    opts = opts or {}
    local eye = opts.cam
    -- Ein Mitspieler im Netz hat hier keine Kamera, aber seine Eingabe weiß, wohin er blickt
    local far = opts.input and pcall(function() return opts.input.dir end)
    if eye == nil then eye = if far then false else cam end
    e:traverse({
        climb = opts.climb,
        auto = opts.auto,
        swim = opts.swim,
        grab = opts.grab,
        jump = opts.jump,
    })
    local b = setmetatable({
        e = e,
        input = opts.input or input,
        cam = eye,
        net = if far then _net() else nil,
        pane = opts.pane or 1,
        stamina = 1,
        breath = 1,
        mode = "foot",
        drain = if opts.stamina == nil then 1 else opts.stamina,
        air = opts.breath or 30,
        rope = opts.rope,
        hook = opts.hook or 14,
        effects = opts.effects ~= false,
        free = true,
        since = 0,
        leaps = e:leaps(),
        line = nil,
        cast = 0,
    }, Body)
    for id, old in all do
        if not old.e.alive then
            old:let_go()
            all[id] = nil
        end
    end
    all[e.id] = b
    return b
end

-- Fallhöhe in Schaden: bis vier Meter nichts, ab zwölf tödlich
function T.fall_damage(speed)
    return clamp((speed - 12.5) / 9, 0, 1.2) ^ 1.4 * 100
end

on("traverse", function(ev)
    local b = all[ev.who.id]
    if not b then return end
    if not ev.who.alive then
        b:let_go()
        return
    end
    b.since = 0
    if ev.what == "land" then
        local hurt = T.fall_damage(ev.speed)
        emit("fall", { who = ev.who, height = ev.value, speed = ev.speed, damage = hurt })
        if ev.speed > 7 and b.cam then b.cam:shake(clamp((ev.speed - 6) * 0.05, 0, 0.7)) end
        if b.effects and ev.speed > 6 then spray.dust(ev.who.pos, 8) end
    elseif ev.what == "splash" and b.effects then
        local w = world:water(ev.who.pos.x, ev.who.pos.z)
        if w then
            local p, k = v3(ev.who.pos.x, w.y, ev.who.pos.z), clamp(ev.speed / 9, 0.1, 1.4)
            spray.drops(p, math.floor(16 + 130 * k), 1 + 4 * k, 0.8 + 2 * k, 0.018)
            world:ripple(p, 0.3 + 0.4 * k, 1 + 3 * k)
        end
    elseif (ev.what == "hang" or ev.what == "climb") and b.effects then
        spray.dust(ev.who:bone("hand_r"), 3)
    end
    if ev.what == "foot" and b.line then b:let_go() end
end)

function Body:pay(x)
    self.stamina = clamp(self.stamina - x * self.drain, 0, 1)
end

-- Wohin ihr Spieler blickt. Im Netz zählt, was auch der Server davon weiß
function Body:look()
    local c = self.cam
    return if c and not self.net then vector.normalize(c.target - c.pos) else self.input.dir
end
-- Der beste Punkt zum Werfen: ein Ding mit der Marke "grapple", das im Bild ist, am besten in Richtung des Sticks
function Body:target()
    if not self.rope then return nil end
    local from, look, input = self.e.pos + UP * 1.5, self:look(), self.input
    local eye = if self.cam and not self.net then self.cam.pos else from
    local ahead = vector.normalize(flat(look))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local side = if vector.magnitude(way) > 0.3 then vector.normalize(way) else ahead
    local best, score = nil, 0.55
    for _, g in world:all("grapple") do
        local d = g.pos - from
        local far = vector.magnitude(d)
        if far < self.hook and far > 2.5 and d.y > 1.2 then
            local s = vector.dot(vector.normalize(g.pos - eye), look)
            s = if s < 0.35 then 0 else s + vector.dot(vector.normalize(flat(d)), side)
            if s > score then
                local hit = world:ray(from, d, far - 0.4)
                if not hit or hit.entity == g then
                    best, score = g, s
                end
            end
        end
    end
    return best
end
function Body:throw(at)
    -- Ein neues Seil gibt es erst, wenn der Server es hat
    if self.net and not self.net.server then return false end
    self:let_go()
    local line = world:spawn({ character = self.rope, pos = at.pos, rope = {} })
    if self.e:grapple(line) then
        self.line = line
        return true
    end
    line:remove()
    return false
end
-- Das Wurfseil bleibt kurz hängen, fällt und verschwindet
function Body:let_go()
    local line = self.line
    self.line = nil
    if not line then return end
    go(function()
        tween(0.5, function(k)
            if line.alive then line.dissolve = k end
        end)
        line:remove()
    end)
end

-- Tasten lesen und den Körper lenken. true: Er ist beschäftigt, das Spiel soll ihn jetzt nicht selbst bewegen.
-- `held` ersetzt einzelne Eingaben, etwa für Bots oder Zwischensequenzen, auch `rope`, die Seiltaste.
function Body:control(dt, held)
    local e, input = self.e, self.input
    if not e.alive then
        self:let_go()
        return true
    end
    self.mode = e:moving()
    self.since += dt
    -- Sprünge seit der letzten Eingabe. Wer neu anfängt, zählt wieder von vorn
    local leaps, again = e:leaps(), self.net and self.net.again
    self:pay(math.max(leaps - self.leaps, 0) * T.leap)
    self.leaps = leaps
    local m, k = self.mode, T.keys
    local rope = input:pressed(if input.pad then k.rope_pad else k.rope)
    if held and held.rope ~= nil then rope = held.rope end
    local o = {
        x = input.x,
        y = input.y,
        view = self:look(),
        jump = input:pressed(k.jump),
        drop = input:pressed(k.drop) and m ~= "foot",
        fast = input:down(k.fast),
        rise = input:down(k.jump) and m == "dive",
        sink = input:down(k.drop) and (m == "dive" or m == "swim" or m == "rope"),
    }
    -- Am Seil lässt Ducken hinab, los lässt die Seiltaste
    if m == "rope" then o.drop = rope end
    if held then
        for k, v in held do
            if k ~= "rope" then o[k] = v end
        end
    end
    self.aim = if m == "foot" or m == "rope" then self:target() else nil
    if self.aim and rope and self:throw(self.aim) then
        o.jump, o.drop = false, false
    end
    -- Am Rand hockt sie sich mit derselben Taste hinab
    if m == "foot" and rope and not self.aim then o.drop = true end
    self:tire(dt, m, vector.magnitude(v3(o.x, o.y)) > 0.2, o)
    e:steer(o)
    if self.effects and not again then spray.tick(self, dt, m) end
    self.free = m == "foot"
    return not self.free
end
-- Melden, aber nicht noch einmal, wenn alte Eingaben wiederholt werden
function Body:say(what, ev)
    ev.who = self.e
    if not (self.net and self.net.again) then emit(what, ev) end
end
-- Ausdauer und Luft
function Body:tire(dt, m, busy, o)
    local cost = T.cost[m]
    if cost then
        self:pay(cost * dt * (if busy then (if o.fast then 1.8 else 1) else 0.45))
        if self.stamina <= 0 and m ~= "swim" and m ~= "dive" and m ~= "ladder" then
            o.drop, o.jump, o.y = true, false, -1
            self:say("exhausted", {})
        end
    elseif self.e.grounded then
        self.stamina = clamp(self.stamina + dt * 0.35, 0, 1)
    end
    if m == "dive" then
        self.breath = clamp(self.breath - dt / self.air, 0, 1)
        if self.breath <= 0 then
            o.rise, o.sink = true, false
            self:say("drowning", { dt = dt })
        end
    else
        self.breath = clamp(self.breath + dt * 0.5, 0, 1)
    end
end
-- Eine eigene Verfolgerkamera für ein geteiltes Bild. `skald/camera` gibt es nur einmal, für das erste
function Body:sight_of()
    if not self.sight then self.sight = require("skald/view").new("third", self.e, { cam = self.cam }) end
    self.sight.cam = self.cam
    return self.sight
end
-- Verfolgerkamera, die sich dem anpasst, was der Körper gerade tut
function Body:camera(lock, dt)
    if not self.cam or not self.e.alive then return end
    local m, input = self.mode, self.input
    local sight = if self.cam ~= cam then self:sight_of() else nil
    local camera, o = sight or camera, if sight then sight.o else camera
    local v = T.view[m] or T.view.foot
    local k = 2.6
    camera.dist, o.height = damp(camera.dist, v[1], k, dt), damp(o.height, v[2], k, dt)
    o.side, o.fov = damp(o.side, v[3], k, dt), damp(o.fov, v[4], k, dt)
    o.low = damp(o.low, if m == "dive" then -75 elseif self.free then -25 else -60, 4, dt)
    o.high = damp(o.high, if m == "dive" then 75 else 62, 4, dt)
    -- Ohne Zutun dreht sie sich langsam dorthin, wo die Wand und der Weg zu sehen sind
    if input.look_x ~= 0 or input.look_y ~= 0 then self.looked = 1.6 end
    self.looked = math.max((self.looked or 0) - dt, 0)
    if self.looked == 0 and (m == "hang" or m == "climb" or m == "ladder" or m == "rappel") then
        local off = wrap(self.e.yaw + clamp(input.x, -1, 1) * -22 - camera.yaw)
        camera.yaw += off * (1 - math.exp(-1.7 * dt))
        camera.pitch = damp(camera.pitch, if input.y > 0.3 then -6 elseif input.y < -0.3 then 26 else 8, 1.3, dt)
    elseif self.looked == 0 and m == "rope" and vector.magnitude(flat(self.e.vel)) > 2.5 then
        camera.pitch = damp(camera.pitch, 6, 1.5, dt)
    end
    if sight then sight:tick(dt, input) else camera.follow(self.e, lock, dt) end
end

-- Kleine Anzeige neben der Figur: Ausdauer und Luft, sichtbar nur, wenn etwas fehlt
function Body:draw()
    if not self.cam or not self.e.alive then return end
    local right = vector.normalize(vector.cross(self.cam.target - self.cam.pos, UP))
    local x, y, seen = ui:project(self.e:bone("chest") + right * 0.55, self.pane)
    if not seen then return end
    if self.stamina < 0.995 then
        local low = self.stamina < 0.25
        local c = if low then { 1, 0.35, 0.2, 0.9 } else { 0.95, 0.86, 0.6, 0.8 }
        ui:ring(x, y, 17, 5, 1, { 0, 0, 0, 0.35 })
        ui:ring(x, y, 17, 5, self.stamina, c)
    end
    if self.breath < 0.995 then
        ui:ring(x, y, 25, 4, 1, { 0, 0, 0, 0.3 })
        ui:ring(x, y, 25, 4, self.breath, { 0.55, 0.85, 1, 0.85 })
    end
    if self.aim and self.aim.alive then
        local a, b, there = ui:project(self.aim.pos, self.pane)
        if there then ui:ring(a, b, 13, 2, 1, { 1, 0.9, 0.65, 0.9 }) end
    end
end

return T
