-- Held, Zustände: setzen, lösen, was gerade erlaubt ist, dazu Ausdauer, Fokus und Gewohnheiten.
local wirkung = require("wirkung")
local B = require("held/basis")
local REGELN = B.REGELN
local E, R = B.WERTE.eingabe, B.WERTE.ausdauer_regeln
local H = {}

-- Gewohnheiten des Spielers für den Boss: jede Art von Tat mit Zeitstempel
function H:merke(was)
    local g = self.gewohnheit
    table.insert(g, { was, time.now })
    if #g > 40 then table.remove(g, 1) end
end

function H:oft(was, s)
    local n = 0
    for _, g in self.gewohnheit do
        if g[1] == was and time.now - g[2] < s then
            n += 1
        end
    end
    return n
end

function H:setze(z, clip, o)
    o = o or {}
    self.f:stumpf()
    wirkung.spur_aus(self.e)
    self.zustand, self.t, self.weg, self.frei, self.drehrate, self.act = z, 0, false, false, o.dreh or 0, o.act
    self.e.vel = v3()
    self.e.root_scale = o.weite or 1
    self.clip = clip
    return self.e:play(clip, { fade = o.fade or 0.10, speed = o.tempo or 1, start = o.start or 0, hold = o.hold })
end

function H:loese(fade)
    self.f:stumpf()
    wirkung.spur_aus(self.e)
    self.zustand, self.t, self.weg, self.frei, self.drehrate, self.act = "frei", 0, true, true, 0, nil
    self.e.root_scale = 1
    self.e:stop(fade or 0.2)
end

function H:fertig(clip)
    if clip ~= self.clip or self.zustand == "tot" or self.zustand == "szene" or self.zustand == "gegriffen" then
        return
    end
    if self.zustand == "boden" then return end
    if self.zustand == "luft" then return end
    self.zustand, self.act, self.weg, self.frei, self.drehrate = "frei", nil, true, true, 0
    self.e.root_scale = 1
    wirkung.spur_aus(self.e)
end

function H:darf(was)
    if self.zustand == "frei" then return true end
    local r = REGELN[self.zustand]
    if not r then return false end
    if self.frei then return true end
    if r.immer and r[was] then return true end
    -- Ein eben begonnener Hieb lässt sich noch in ein Ausweichen umlenken
    if was == "dodge" and self.zustand == "hieb" and self.t < E.frueh then return true end
    if was == "dodge" and self.zustand == "schritt" and self.t > 0.17 then return true end
    return self.weg and r[was] or false
end

function H:zahle(n)
    self.ausdauer = math.max(R.tiefst, self.ausdauer - n)
    self.warte = R.pause
end

function H:kann() return self.ausdauer >= R.mindest end
function H:fokus_plus(n) self.fokus = math.min(self.max_fokus, self.fokus + n) end

return H
