-- Orun, der Gegner der Höhle. Diese Datei baut ihn auf und schaltet ihn um, seine Teile liegen im Ordner orun/.
--   local orun = require("orun"); local b = orun.neu(world:find("orun"), h, drache)
--       h = Held aus held.luau, drache = Adapter oder nil
--   b:warten()  kniet      b:kaempfen(stufe)  beginnt      b:lenken(dt)  jeden Schritt      b:ruhe()  hört auf
-- Meldet: orun_wende, orun_faellt { b, stufe }, orun_bricht, orun_nova. Zahlen in werte/orun.toml.
local kern = require("kern")
local O = require("orun/basis")
local WERTE, RHY = O.WERTE, O.RHY
local M = { WERTE = WERTE }

-- Jeder Teil bringt seine Methoden mit
local B = {}
B.__index = B
local TEILE = {
    require("orun/koerper"),
    require("orun/zeichen"),
    require("orun/angriff"),
    require("orun/denken"),
    require("orun/feuer"),
    require("orun/blitzruf"),
    require("orun/glefe"),
    require("orun/griff"),
    require("orun/nova"),
    require("orun/wende"),
    require("orun/einstecken"),
    require("orun/lenken"),
}
for _, teil in TEILE do
    for name, f in teil do
        B[name] = f
    end
end

function M.neu(e, h, drache)
    local f = kern.neu(e, { leben = WERTE.leben, haltung = WERTE.haltung, team = "orun" })
    local b = setmetatable({
        e = e,
        f = f,
        h = h,
        drache = drache,
        stufe = 1,
        zustand = "wartet",
        anzeigename = WERTE.name,
        flag = {},
        zuletzt = {},
        neben_ = {},
        sachen = {},
        drehrate = 0,
        tempo = 1,
        verzug_t = 0,
        uhr = 0,
        nah_t = 0,
        feuer = 0,
        feuer_t = 0,
        weite = 0,
        waffe = world:find(e.name .. "_weapon"),
        gang = nil,
        brennt = false,
        heil_t = 9,
    }, B)
    f.b = b
    f.zeichen = function(_, n, w) b:zeichen(n, w) end
    f.fertig = function(_, c)
        if c == b.clip then b.flag.ende = true end
    end
    f.abwehr = function(_, act)
        if f.unverwundbar > 0 or b.zustand == "szene" or b.zustand == "wartet" then return "daneben" end
        return "durch"
    end
    b.lampe = world:spawn {
        name = "klingenlicht",
        pos = { 0, -5, 0 },
        light = { pos = { 0, 0, 0 }, color = { 0.28, 1, 0.62 }, power = 0, range = 15, radius = 0.35, flicker = 0.25 },
    }
    on("treffer", function(ev)
        if ev.f == f then
            b:getroffen(ev)
        elseif ev.f == h.f and ev.von == f then
            b:traf(ev)
        end
    end)
    on("parade", function(ev)
        if ev.von == f then b:pariert(ev) end
    end)
    on("haltung_bricht", function(ev)
        if ev.f == f then b:brechen() end
    end)
    on("gefallen", function(ev)
        if ev.f == f then b:fallen() end
    end)
    on("gegriffen", function(ev)
        if ev.von == f then b.hat = true end
    end)
    on("vollstreckung", function(ev)
        if ev.ziel == f then b:opfern() end
    end)
    on("zeichen:stich", function(ev)
        if ev.f == h.f then b:vollstreckt("stich") end
    end)
    on("zeichen:schnitt", function(ev)
        if ev.f == h.f then b:vollstreckt("schnitt") end
    end)
    on("step", function(ev)
        if ev.who == e then b:schritt(ev) end
    end)
    M.b = b
    return b
end

function B:warten()
    self:halt()
    self.zustand = "wartet"
    self.e:base("warten")
    self.e:stop(0)
end

function B:szene()
    self:halt()
    self:raeumen()
    self.zustand = "szene"
end

function B:kaempfen(stufe)
    self:halt()
    self.stufe = stufe or self.stufe
    self.tempo = RHY[self.stufe].tempo
    self.uhr = 0
    self.drache_t = nil
    self.zuletzt = {}
    if self.stufe >= 3 and not self.gewandelt then
        self.gewandelt = true
        self.f.max, self.f.leben, self.f.gezeigt = WERTE.leben2, WERTE.leben2, WERTE.leben2
        self.f.max_haltung, self.f.haltung = WERTE.haltung2, WERTE.haltung2
        self.anzeigename = WERTE.name2
        self.brennt = true
        self.feuer = 1
    end
    self:gestalt(self.stufe >= 3)
    self.f.haltung_fest = false
    self.f.unverwundbar = 0
    self.f.offen = false
    self:grund()
    self.e:stop(0.3)
    self:los(if self.stufe == 3 then 1.5 elseif self.stufe == 1 then 0.5 else nil)
end

function B:ruhe()
    self:halt()
    self:raeumen()
    self.zustand = "szene"
    self:grund()
end

return M
