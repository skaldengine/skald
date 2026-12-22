-- Der weiße Drache im Kampf. Dünne Schicht über drachenflug.luau: nur diese Datei und ihr Ordner drache/ kennen dessen
-- Schnittstelle.
--   local d = drache.neu()      d:herein()  kommt durch die Öffnung      d:kreist()      d:schweif(boss, act)
--   d:atem(boss, act)      d:fort()
-- schweif und atem geben ihre Dauer zurück und melden Treffer über kern.
local kern, W, flug = require("kern"), require("wirkung"), require("drachenflug")
local M = {}
-- Laub, Gischt und Furchen gehören nach draußen, in der Höhle macht der Kampf seine Wirkungen selbst
flug.wirkung = 0

local D = { schweif = require("drache/schweif").schweif, atem = require("drache/atem").atem }
D.__index = D

local OBEN, KREIS = 27, 21
-- Der schräge Schacht in der Decke, dem Tageslicht entlang: Mitte und Richtung hinaus
local LOCH, HINAUS = v3(22, 45, -13.8), v3(0.424, 0.866, -0.265)

function M.neu() return setmetatable({}, D) end

-- Ein unsichtbarer Punkt am Kopf, dem Einstellungen folgen können: look = "drachenblick"
local punkt = nil

function M.update(dt)
    flug.update(dt)
    punkt = punkt
        or world:find("drachenblick")
        or world:spawn { name = "drachenblick", pos = { 0, 30, -4 }, light = { power = 0, range = 0.1 } }
    local d = flug.liste[1]
    punkt.pos = if d and d.p then d.p[4] else kern.mitte + v3(0, 38, -4)
end

function D:da() return self.d ~= nil end

function D:weg()
    self.tut = nil
    if self.lauf then
        stop(self.lauf)
        self.lauf = nil
    end
    if self.d then
        flug.weg(self.d)
        self.d = nil
    end
end

local function wesen(self, v)
    self:weg()
    self.d = flug.neu(
        world:spawn { name = "drache", character = "drache", pos = { 0, 120, 0 }, glow = 1.2, snow = 0 },
        { v = v or 22, saat = rand(0, 50) }
    )
    return self.d
end

-- Kreisbahn hoch in der Halle, endlos
local function runde(self, w, n)
    local p = {}
    for i = 1, n do
        w += 34 * self.rechts
        p[i] =
            { kern.mitte + dir_of(w) * (KREIS + 3 * math.sin(w * 0.031)) + UP * (OBEN + 3.5 * math.sin(w * 0.017)), 21 }
    end
    self.w = w
    return p
end

function D:kreist()
    local d = self.d
    if not d then return end
    local k = d:kopf()
    self.rechts = self.rechts or 1
    self.w = yaw_to(kern.mitte, k)
    d.nachschub = function(x) x:fliege(runde(self, self.w, 6)) end
    d:fliege(runde(self, self.w, 8))
    d.blick = nil
end

-- Herab durch die Öffnung, einmal tief hinter dem Boss vorbei, dann hinauf in den Kreis
function D:herein()
    local d = wesen(self, 34)
    self.rechts = 1
    local m = kern.mitte
    d:fliege({
        { LOCH + HINAUS * 66, 34 },
        { LOCH + HINAUS * 30, 38 },
        {
            LOCH + HINAUS * 4,
            42,
            ruf = function()
                W.beben(1.0)
                W.klang("drache_vorbei", LOCH, { pitch = 0.75, range = 200 })
                if M.durchbruch then M.durchbruch() end
            end,
        },
        { LOCH - HINAUS * 16, 42 },
        { m + v3(-5, 13.5, 1), 38 },
        { m + v3(-19, 11, -6), 30 },
        { m + v3(-12, 9.5, -20), 25 },
        { m + v3(7, 10, -21), 22 },
        { m + v3(22, 16, -12), 22 },
        { m + v3(24, 24, 8), 22 },
    }, { neu = true, v = 34 })
    d.nachschub = function(x)
        self.w = yaw_to(m, (x:kopf()))
        x:fliege(runde(self, self.w, 6))
    end
end

function D:fort(neu)
    if neu then wesen(self, 24) end
    local d = self.d
    if not d then return end
    if self.lauf then
        stop(self.lauf)
        self.lauf = nil
    end
    self.tut = nil
    d.maul = 0
    local m = kern.mitte
    d.nachschub = function() self:weg() end
    d:fliege({
        { m + v3(-21, 9, 6), 24 },
        { m + v3(-17, 12, -12), 24 },
        { m + v3(0, 19, -19), 24 },
        { LOCH - HINAUS * 17, 25 },
        { LOCH, 28 },
        { LOCH + HINAUS * 30, 34 },
        { LOCH + HINAUS * 90, 42 },
        LOCH + HINAUS * 170,
    }, { neu = neu, v = 24 })
end

return M
