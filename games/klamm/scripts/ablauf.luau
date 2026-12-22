-- Der ganze Kampf von Titel bis Sieg, Teile in ablauf/. Eine Szene ruft nur dies auf:
--   local ablauf = require("ablauf")
--   function start() ablauf.start{ held = "held", orun = "orun", titel = true } end
--   function tick(dt) ablauf.tick(dt) end      function draw() ablauf.draw() end
-- Wahlfrei: titel = false (gleich am Eingang), eingang = v3(0, 0, 19), eingang_yaw = 0, sieg = function() … end (nach
-- der letzten Szene)
-- Orun steht in der Szene bei (0, 0, -9) mit Blick nach +z, der Held kommt von +z.
local M = require("ablauf/stand")
local kern, W, K, A = require("kern"), require("wirkung"), require("kamera"), require("anzeige")
local held, orun, drache, story = require("held"), require("orun"), require("drache"), require("skald/story")
local mag = vector.magnitude
local h, b
local haken, gesten = require("ablauf/haken"), require("ablauf/gesten")
local blickfang = require("ablauf/blickfang")
require("ablauf/aufstellen")
require("ablauf/szenen")
require("ablauf/menue")
require("geist")
local LINIE = 12.5 -- überschreitet der Held diesen Abstand zur Mitte, beginnt es

function M.start(o)
    M.O = o or {}
    M.O.eingang = M.O.eingang or v3(0, 0, 19)
    M.O.eingang_yaw = M.O.eingang_yaw or 0
    h = held.neu(world:find(M.O.held or "held"))
    b = orun.neu(world:find(M.O.orun or "orun"), h, nil)
    M.h, M.b = h, b
    haken()
    gesten()
    blickfang()
    M.aufstellen()
    on("treffer", function(ev)
        if ev.f == b.f then A.schaden(ev.menge) end
    end)
    on("gefallen", function(ev)
        if ev.f == h.f and M.phase ~= "tod" then M.lauf = go(M.tod) end
    end)
    on("orun_faellt", function(ev)
        if h.f:tot() then return end
        M.lauf = go(if ev.stufe <= 2 then M.wandlung else M.sieg)
    end)
    on("orun_nova", function()
        go(function()
            wait(0.6)
            A.tipp = { k = "sprint", s = "In den goldenen Kreis", t = 0, d = 3.4 }
        end)
    end)
    if M.O.titel and not store.titel_aus then
        M.setze("titel")
        M.musik("musik_titel", 0.6, 1)
        K.titel = 0
    else
        M.setze("eingang")
    end
end

-- Langsamer Blick in die Arena, bis jemand beginnt
local function titelblick(r, dt)
    K.titel += r
    local w = math.rad(24 + 10 * math.sin(K.titel * 0.05))
    cam.pos = v3(math.sin(w) * 9 + 1.5, 1.25, math.cos(w) * 9 - 2)
    cam.target = v3(-0.4, 2.5, -9)
    cam.fov = 40
    cam.see_through = 0
    story.update(r)
    W.update(dt)
    W.fuehrung(h.e, b.e, 0.6)
end

-- Am Rand schlägt Jadefeuer hoch: hier geht es nicht hinaus
local function randfeuer()
    local p = flat(h.e.pos)
    local l = mag(p)
    if l > 14.8 then
        local w = yaw_to(v3(), p)
        for _ = 1, 2 do
            local x = dir_of(w + rand(-22, 22)) * 17.7
            fx:burst {
                kind = "flamme",
                pos = x + UP * 0.1,
                count = 1,
                area = v3(0.2, 0.05, 0.2),
                vel = UP * 1.6,
                spread = 0.3,
                size = 0.5,
                grow = 0.6,
                life = 0.7,
                color = { 0.5, 3.0, 1.7, 0.9 * clamp((l - 14.8) / 1.6, 0, 1) },
            }
        end
    end
end

-- Herzschlag, wenn es knapp wird
local function herzschlag()
    local arm = M.phase == "kampf" and h.f.leben < 30 and not h.f:tot()
    if arm ~= M.herz then
        M.herz = arm
        audio:loop("herz", "herz", if arm then 0.8 else 0, 0.5)
    end
end

function M.tick(dt)
    local r = time.real_dt
    M.t += r
    if input:pressed("pause") and not story.active and M.phase ~= "titel" and M.phase ~= "tod" then
        M.pausieren(not M.pause)
    end
    if M.pause then
        time.scale = 0
        return
    end
    if M.phase == "titel" then
        titelblick(r, dt)
        return
    end
    if M.phase == "eingang" and mag(flat(h.e.pos)) < LINIE then M.lauf = go(M.auftritt) end
    if input:pressed("lock") and M.phase == "kampf" then
        M.erfasst = not M.erfasst
        audio:play("ui_auswahl", { vol = 0.5 })
    end
    local ziel = if M.phase == "kampf" and M.erfasst and not b.f:tot() then b.f else nil
    if story.active or M.phase == "szene" and h.zustand == "szene" then
        h.gesperrt = true
        h:lenken(dt, nil)
        h.gesperrt = false
    else
        h:lenken(dt, ziel)
    end
    b:lenken(dt)
    kern.update(dt)
    if h.zustand ~= "gegriffen" and not story.active then kern.halten(h.e) end
    if M.phase == "kampf" then randfeuer() end
    W.update(dt)
    drache.update(dt)
    story.update(r)
    W.fuehrung(h.e, b.e, 1 - clamp(b.e.dissolve or 0, 0, 1))
    K.weite = b.weite or 0
    if not story.active then K.folge(h, ziel, dt) end
    A.update(dt, h, h.im_kampf)
    herzschlag()
end

return M
