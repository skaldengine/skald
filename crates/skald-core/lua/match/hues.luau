-- Farben der Mannschaften, die auch auseinanderhält, wer Rot und Grün oder Blau und Gelb schlecht unterscheidet
-- (Einstellung access.team_colours). Jede bekommt die Farbe, die ihrer eigenen am nächsten ist: Rot wird Orange,
-- nicht Blau. Gilt für Anzeige und Zeichen, die Figuren behalten ihre Werkstoffe.
local H = {}
local SAFE = {
    blue_orange = {
        teams = { { 0.30, 0.62, 1.0 }, { 1.0, 0.60, 0.10 }, { 1.0, 0.95, 0.62 }, { 0.74, 0.74, 0.80 } },
        good = { 0.40, 0.70, 1.0, 1 }, bad = { 1.0, 0.56, 0.08, 1 },
    },
    red_cyan = {
        teams = { { 1.0, 0.30, 0.28 }, { 0.25, 0.86, 0.92 }, { 1.0, 0.94, 0.90 }, { 0.62, 0.62, 0.68 } },
        good = { 0.30, 0.90, 0.95, 1 }, bad = { 1.0, 0.26, 0.24, 1 },
    },
}
local mode, of, map
local worn, own = "game", nil

on("setting", function() mode = nil end)
function H.mode()
    if not mode then
        mode = settings:get("access.team_colours")
        of = nil
    end
    return mode
end
-- Abstand zweier Farbtöne, die Helligkeit zählt nicht
local function apart(a, b)
    local x, y, d = (a[1] + a[2] + a[3]) / 3, (b[1] + b[2] + b[3]) / 3, 0
    for i = 1, 3 do
        d += (a[i] - x - b[i] + y) ^ 2
    end
    return d
end
-- Das ähnlichste Paar zuerst, dann das nächste
local function share(teams, set)
    local pairs_, out, taken = {}, {}, {}
    for i, t in teams do
        for k, c in set do
            table.insert(pairs_, { t = t.name, k = k, d = apart(t.color, c), n = i * 10 + k })
        end
    end
    table.sort(pairs_, function(a, b) return if a.d == b.d then a.n < b.n else a.d < b.d end)
    for _, x in pairs_ do
        if out[x.t] or taken[x.k] then continue end
        out[x.t], taken[x.k] = set[x.k], true
    end
    return out
end
-- Farbe der Mannschaft `t` aus `teams`
function H.of(teams, t)
    local set = SAFE[H.mode()]
    if not set then return t.color end
    if of ~= teams then
        of, map = teams, share(teams, set.teams)
    end
    return map[t.name] or t.color
end
-- Gut und schlecht in der Anzeige. `look`: ihre Farben, die eigenen kommen zurück, sobald der Spieler es will
function H.look(look)
    local m = H.mode()
    if m == worn then return end
    own = own or { look.good, look.bad }
    worn = m
    local s = SAFE[m]
    look.good, look.bad = if s then s.good else own[1], if s then s.bad else own[2]
end

return H
