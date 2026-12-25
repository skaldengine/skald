-- Geisterschlag: hinter dem Helden erhebt sich eine Gestalt aus Licht und schlägt mit ihm zusammen zu.
-- Hört auf "geist_beginnt" aus held.luau, mehr ist nicht zu tun: require("geist")
local kern, W, K = require("kern"), require("wirkung"), require("kamera")
local M = {}
local GOLD = { 7, 5, 2.3, 1 }
local norm = vector.normalize
local HUELLE = {}
for _, m in
    {
        "w_tunic",
        "w_pants",
        "w_scarf",
        "w_cloak",
        "w_leather",
        "w_leather2",
        "w_glove",
        "w_boot",
        "w_iron",
        "w_gold",
        "w_skin",
        "w_eye",
        "w_fur",
    }
do
    HUELLE[m] = "geisterlicht"
end

on("geist_beginnt", function(ev)
    go(function()
        local h = ev.h
        local e, z = h.e, h.ziel
        local r = dir_of(if z then yaw_to(e.pos, z.e.pos) else e.yaw)
        -- So weit hinten, dass die Klinge das Ziel trifft
        local seite = if rand() < 0.5 then 1 else -1
        local quer = dir_of(yaw_to(v3(), r) + 90) * seite
        local ab = if z then clamp(dist(e.pos, z.e.pos) - 4.3, -3.4, 0.6) else -2.2
        local g = world:spawn {
            name = "geist",
            character = "geist",
            pos = e.pos + r * ab - quer * 1.1,
            rot = { e.yaw, 0, 0 },
            paint = HUELLE,
            glow = 1,
        }
        M.e = g
        g.dissolve = 0.98
        g.solid, g.hurtable = false, false
        g:play("geist", { fade = 0 })
        local wa = world:find("geist_weapon")
        if wa then
            wa.tint = { 1, 0.85, 0.5, 0.9 }
            wa.glow = 6
        end
        local l = world:spawn {
            name = "geistlicht",
            pos = g.pos + UP * 3.4,
            light = { pos = { 0, 0, 0 }, color = { 1, 0.78, 0.42 }, power = 0, range = 24, radius = 1.4 },
        }
        W.klang("geist", e.pos, { vol = 1, range = 90 })
        W.ring(e.pos, 0.3, 4.5, 0.8, { 5, 3.6, 1.6, 0.9 }, 0.5)
        W.kante = 0.8
        W.zeitlupe(0.55, 0.45, 0.3)
        -- Der Blick geht zur Seite, damit Geist, Held und Gegner im Bild stehen
        if K then
            go(function()
                K.moment(1.75, function(q)
                    local k = smooth(q / 1.2)
                    local m = e.pos + r * 1.7
                    return m - r * lerp(6.4, 5.4, k) + quer * lerp(4.6, 6.6, k) + UP * lerp(1.0, 1.5, k),
                        m + UP * lerp(2.6, 2.1, k),
                        lerp(56, 60, k),
                        0
                end, { ein = 0.35, zurueck = 0.7, abbruch = function() return h.f:tot() end })
            end)
        end
        local t, spur, geschlagen = 0, false, false
        while t < 1.62 do
            local dt = time.dt
            t += dt
            local da = smooth(t / 0.45) * (1 - smooth((t - 1.22) / 0.4))
            g.dissolve = 1 - 0.72 * da
            if wa and wa.alive then wa.dissolve = 1 - 0.95 * da end
            l.power = 70 * da
            l.pos = g.pos + UP * 4.2 + r * 2.2 + quer * 2.2
            -- Bis zum Schlag folgt er dem Ziel, halb neben dem Helden, damit der zu sehen bleibt
            if t < 0.86 then
                local zi = if z then z.e.pos else e.pos + r * 3.2
                r = norm(flat(zi - e.pos) + v3(0, 0, 1e-4))
                local st = e.pos - quer * 1.1 - r * 1.2
                local w = yaw_to(st, zi)
                st = zi - dir_of(w) * clamp(dist(st, zi), 4.1, 4.5)
                g.pos = v3(st.x, e.pos.y, st.z)
                g.yaw = w
            end
            for _ = 1, 3 do
                local p = g.pos + v3(rand(-0.9, 0.9), rand(0.2, 5.4), rand(-0.9, 0.9))
                fx:burst {
                    kind = "cinders",
                    pos = p,
                    count = 1,
                    vel = UP * 2.2,
                    spread = 0.5,
                    size = 0.016,
                    life = 0.8,
                    color = GOLD,
                }
            end
            if t < 0.8 then
                local d = dir_of(rand(0, 360))
                fx:burst {
                    kind = "cinders",
                    pos = e.pos + d * 3 + UP * rand(0.2, 3),
                    count = 2,
                    vel = -d * 5 + UP,
                    spread = 0.2,
                    size = 0.014,
                    life = 0.55,
                    drag = 0,
                    color = GOLD,
                }
            end
            if t > 0.84 and not spur then
                spur = true
                W.spur(g, { 6, 4.2, 1.8, 0.9 }, 0.42, 0.2)
                W.klang("hieb_schwer", e.pos, { pitch = 0.6, range = 90 })
            end
            if t > 1.02 and not geschlagen then
                geschlagen = true
                local _, s = g:blade()
                local p = v3(s.x, world:ground(s.x, s.z), s.z)
                if z and dist(p, z.e.pos) > 2.5 and dist(p, z.e.pos) < 4.5 then
                    p = z.e.pos + norm(p - z.e.pos + v3(0, 0, 0.001)) * 1.2
                end
                W.zeichen("riss", p, rand(0, 360), 3.2, 5, { glut = 1, farbe = "bannrunen" })
                W.steine(p, 50, 8)
                W.staub(p, 40, 0.45, 5)
                W.funken(p + UP * 0.2, UP, 120, GOLD)
                W.ring(p, 0.6, 9, 0.6, { 7, 5, 2.2, 1 }, 1.1)
                W.licht(p + UP * 1.5, { 1, 0.8, 0.45 }, 380, 0.45, 30)
                W.beben(1.4)
                W.halt(0.10)
                W.klang("glefe_schlag", p, { pitch = 0.8, range = 100 })
                local w = h.WERTE.hiebe.geist
                kern.flaeche(h.f, {
                    ort = p,
                    radius = 3.0,
                    act = { name = "geist", schaden = w.schaden, haltung = w.haltung, stark = true },
                    hoehe = 4,
                })
            end
            wait(0)
        end
        W.spur_aus(g)
        g:remove()
        l:remove()
        if wa and wa.alive then wa:remove() end
        M.e = nil
    end)
end)

return M
