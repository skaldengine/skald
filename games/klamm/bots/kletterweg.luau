-- scene: klamm
-- time: 120
-- Abseits des Wegs: die Leiter hinauf, über die Hochfläche, am Seil hinab, frei die Wand hinauf, dann durch den Kessel
-- schwimmen und tauchen und am Ufer wieder auf den Weg. Schlägt fehl bei falschen Höhen, wenn etwas im Fels steckt,
-- ein Griff rutscht oder der Held danach nicht mehr auf dem Weg geht.
local TIEF, RUTSCH, DANEBEN = 0.03, 0.02, 0.035
local e, stelle = nil, "Anfang"
local schlimm = { deep = 0, slip = 0, miss = 0 }
local folge = { deep = 0, slip = 0, miss = 0 }
local yield = coroutine.yield
store.klamm = nil

local function m() return e:moving() end
local function steht() return (m() == "foot" or m() == "off") and e.grounded end
local function stock(weg, dazu)
    local d = flat(weg)
    if vector.magnitude(d) > 1 then d = vector.normalize(d) end
    local f = vector.normalize(flat(cam.target - cam.pos))
    local a = { x = vector.dot(d, vector.cross(f, UP)), y = vector.dot(d, f) }
    for k, v in dazu or {} do
        a[k] = v
    end
    return a
end
local function bis(fertig, eingabe, was, zeit)
    local t0 = time.now
    while not fertig() do
        if time.now - t0 > (zeit or 8) then
            local p = e.pos
            fail(string.format("%s: %s nicht erreicht, %s bei %.2f %.2f %.2f", stelle, was, m(), p.x, p.y, p.z))
        end
        yield(if type(eingabe) == "function" then eingabe() else eingabe)
    end
end
local function warte(s)
    local t0 = time.now
    bis(function() return time.now - t0 > s end, {}, "Zeit", s + 1)
end
local function gehe(x, z, nah)
    local ziel = v3(x, 0, z)
    bis(function() return dist(e.pos, ziel) < (nah or 0.3) and steht() end, function()
        return stock((ziel - e.pos) * 9)
    end, `Punkt {x} {z}`, 9)
end
local function hoch(y, spiel)
    bis(steht, {}, "fester Boden", 4)
    warte(0.3)
    if math.abs(e.pos.y - y) > (spiel or 0.2) then
        fail(string.format("%s: steht auf %.2f statt %.2f", stelle, e.pos.y, y))
    end
end
local function tippe(weg, taste)
    return function() return stock(weg, { [taste] = math.floor(time.now * 5) % 2 == 0 }) end
end
local function ist(...)
    local namen = { ... }
    return function() return table.find(namen, m()) ~= nil end
end
local WEST, OST = v3(-1, 0, 0), v3(1, 0, 0)

local lauf = coroutine.create(function()
    warte(1)
    hin(66)
    warte(0.5)
    stelle = "Leiter"
    gehe(-6.6, 9.4)
    gehe(-8.1, 9.0)
    bis(ist("ladder"), function() return stock(v3(-1, 0, (8.7 - e.pos.z)) * 9) end, "die Leiter", 6)
    bis(steht, { y = 1 }, "die Hochfläche", 25)
    hoch(6.45, 0.25)

    stelle = "Seil"
    gehe(-10.6, 6.5)
    gehe(-9.6, 2.6, 0.2)
    warte(0.3)
    -- Langsam zur Kante, wie jemand, der hinabsehen will
    bis(ist("rappel", "rope", "rope_on"), tippe(OST * 0.3, "use"), "das Seil", 6)
    bis(steht, { y = -1 }, "der Boden", 14)
    hoch(0.85, 0.35)

    stelle = "Wand"
    gehe(-7.9, 3.3)
    gehe(-7.6, 4.6)
    bis(ist("climb", "hang"), tippe(WEST, "jump"), "die Wand", 6)
    bis(steht, { y = 1 }, "die Hochfläche", 30)
    hoch(6.55, 0.3)

    stelle = "Kessel"
    hin(104)
    warte(0.5)
    local davor = spiel().s.s
    bis(ist("swim", "dive"), tippe(OST, "jump"), "das Wasser", 8)
    bis(function() return e.pos.z < -33 end, function()
        return stock(v3(-8.5, 0, -36) - e.pos)
    end, "die Mitte", 16)
    bis(ist("dive"), function() return stock(v3(0, 0, -1), { dodge = true }) end, "der Grund", 4)
    warte(0.5)
    bis(ist("swim"), { jump = true }, "die Luft", 8)
    stelle = "Ufer"
    bis(function() return steht() and e.pos.y > 0 end, function()
        return stock((v3(-13, 0, -39) - e.pos) * 3)
    end, "das Ufer", 16)
    hoch(0.3, 0.25)
    if e.wet < 0.5 then fail("Er ist nicht nass") end
    -- Und weiter wie jeder andere: der Streifen hält ihn wieder
    local s = spiel().s
    if s.s < davor + 6 then fail(string.format("Das Schwimmen führte nur von %.1f nach %.1f m", davor, s.s)) end
    local ab = s.s
    bis(function() return s.s > ab + 3 end, function() return stock(s:ort(s.s + 2) - e.pos) end, "der Weg", 6)
    if m() ~= "off" then fail("Auf dem Weg klettert er noch") end
end)

return function()
    if not e then
        if not spiel or not spiel().h then return {} end
        e = spiel().h.e
    end
    if m() ~= "off" then
        local g = e:grips()
        for k, hoechst in { deep = TIEF, slip = RUTSCH, miss = DANEBEN } do
            schlimm[k] = math.max(schlimm[k], g[k])
            folge[k] = if g[k] > hoechst then folge[k] + 1 else 0
            if folge[k] > 3 then
                local wer = if k == "deep" then g.part else g.limb
                fail(string.format("%s: %s %.1f cm an %s, Zustand %s", stelle, k, g[k] * 100, wer, m()))
            end
        end
    end
    local ok, a = coroutine.resume(lauf)
    if not ok then error(a) end
    if coroutine.status(lauf) == "dead" then
        local s = schlimm
        pass(string.format("Im Fels %.1f cm, gerutscht %.1f cm", s.deep * 100, s.slip * 100))
    end
    return a or {}
end
