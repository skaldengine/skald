-- Orun, jeden Schritt: drehen, gehen, springen, dazu das Feuer an Klinge und Klaue.
local kern, W = require("kern"), require("wirkung")
local O = require("orun/basis")
local mag, norm = vector.magnitude, vector.normalize
local WERTE, GANG = O.WERTE, O.GANG
local B = {}

function B:lenken(dt)
    local e, h = self.e, self.h
    self.uhr += dt
    self.seit = (self.seit or 9) + dt
    local d = self:abstand()
    self.nah_t = if d < 3 then self.nah_t + dt else math.max(0, self.nah_t - dt * 2)
    if h.zustand == "heilen" and self.war ~= "heilen" then self.heil_t = 0 end
    self.war = h.zustand
    self.heil_t += dt
    -- Haltung erholt sich, wenn man ihn in Ruhe lässt
    if self.seit > 4 and not self.f.haltung_fest and self.f.haltung > 0 then
        self.f.haltung = math.min(self.f.max_haltung, self.f.haltung + WERTE.haltung_erholung * dt)
    end
    -- Verzögerter Schlag: der Arm hält kurz an und zittert
    if self.verzug_t > 0 then
        self.verzug_t -= dt
        if self.verzug_t <= 0 then e.clip_speed = self.clip_tempo end
    end
    if self.drehrate > 0 and self.zustand == "angriff" then
        turn(e, yaw_to(e.pos, h.e.pos), self.drehrate * (if self.verzug_t > 0 then 0.35 else 1), dt)
    end
    if self.zielt and self.zustand == "angriff" and self.weg and self.weg > 0 then
        e.root_scale = clamp((d - self.zielab) / (self.weg * e.scale), -0.75, 1.35)
    end
    -- Sprung und Wirbel
    if self.schneidet and self.act then kern.schaft(self.f, h.f, self.act) end
    local g = self.flug
    if g then
        g.t += dt
        local q = clamp(g.t / g.d, 0, 1)
        local p = lerp(g.a, g.z, q)
        e.pos = v3(p.x, e.pos.y, p.z)
    end
    if self.wirbelt then
        local r = norm(flat(h.e.pos - e.pos) + v3(0, 0, 0.001))
        self.wr = if self.wr then norm(lerp(self.wr, r, 1 - math.exp(-1.7 * dt)) + v3(0, 0, 1e-4)) else r
        e.vel = self.wr * (if d > 1.4 then 3.7 else 0.8)
    elseif self.wr then
        self.wr = nil
        e.vel = v3()
    end
    -- Gehen
    local k = self.gang
    if k then
        local r = norm(flat(h.e.pos - e.pos) + v3(0, 0, 0.001))
        local q = v3(-r.z, 0, r.x) * (k.seite or 1)
        local v = v3()
        if k.art == "heran" then
            v = r * GANG.schreiten
        elseif k.art == "eilt" then
            v = r * GANG.eilen
        elseif k.art == "weg" then
            v = r * -GANG.kreisen + q * 0.5
        elseif k.art == "kreist" then
            v = q * GANG.kreisen + r * clamp((d - 5) * 0.5, -0.8, 1.0)
        end
        -- Vom Rand weg, sonst klemmt er sich fest
        local m = flat(e.pos)
        if mag(m) > 13 and k.art ~= "eilt" and k.art ~= "heran" then
            v -= norm(m) * 1.6
        end
        e.vel = v
        if k.art ~= "ruht" then
            turn(
                e,
                yaw_to(e.pos, h.e.pos),
                (if self.stufe >= 3 then GANG.wenden2 else GANG.wenden) * (if k.art == "wendet" then 1.7 else 1),
                dt
            )
        end
    elseif self.zustand == "frei" and not self.wirbelt then
        e.vel = v3()
    end
    if self.zustand ~= "wartet" and self.zustand ~= "szene" then e:look(h.e) end
    if self.zustand ~= "szene" and self.zustand ~= "wartet" then kern.halten(e, 15.8) end
    -- Im Rauch bleibt er nie länger als anderthalb Sekunden
    self.weg_t = if e.visible then 0 else (self.weg_t or 0) + dt
    if self.weg_t > 1.5 then
        e.visible, e.hurtable, e.solid = true, true, true
        if self.waffe and not self.ohne then self.waffe.visible = true end
    end
    self:brennen(dt)
end

-- Jadefeuer entlang der Klinge und an der Klaue
function B:brennen(dt)
    local e = self.e
    if self.brennt and e.visible and not self.ohne then
        self.feuer_t += dt * 110
        local a, s = e:blade()
        while self.feuer_t > 1 do
            self.feuer_t -= 1
            fx:burst {
                kind = "flames",
                pos = lerp(a, s, rand(0.5, 1)),
                count = 1,
                area = v3(0.05, 0.05, 0.05),
                vel = UP * 1.6,
                spread = 0.25,
                size = 0.21,
                grow = 0.4,
                life = 0.24,
                color = W.jade,
            }
        end
        if rand() < dt * 9 then W.glut(lerp(a, s, rand()), 1, 0.8) end
        if self.stufe >= 3 and rand() < dt * 3 then
            W.knistern(
                lerp(a, s, rand()),
                lerp(a, s, rand()) + v3(rand(-0.5, 0.5), rand(-0.5, 0.5), rand(-0.5, 0.5)),
                0.8
            )
        end
        self.lampe.pos = lerp(a, s, 0.6)
        self.lampe.power = 26 + 6 * math.sin(time.now * 13) + (self.lampe_plus or 0)
    else
        self.lampe.power = 0
    end
    if self.krallt then
        local p = e:bone("hand_l")
        fx:burst {
            kind = "flames",
            pos = p,
            count = 2,
            area = v3(0.15, 0.15, 0.15),
            vel = v3(),
            spread = 0.4,
            size = 0.32,
            grow = 0.4,
            life = 0.3,
            color = W.jade,
        }
        if rand() < dt * 9 then W.knistern(p, p + v3(rand(-0.9, 0.9), rand(-0.9, 0.9), rand(-0.9, 0.9)), 0.8) end
    end
end

return B
