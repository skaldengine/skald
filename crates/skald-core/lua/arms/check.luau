-- Für `skald check`: liest alle Waffen, Fähigkeiten, Zustände und Partien und nennt, was falsch ist und was
-- sie brauchen.
local M = {}

-- Modelle und Klänge irgendwo in einer Tabelle
local function walk(t, at, out)
    for k, v in t do
        if k == "model" and type(v) == "string" and v ~= "" then
            table.insert(out.models, { v, at })
        elseif (k == "sound" or k == "loop") and type(v) == "string" and v ~= "" then
            table.insert(out.sounds, { v, at })
        elseif type(v) == "table" then
            walk(v, at, out)
        end
    end
end
local function weapon(w, at, out)
    walk(w, at, out)
    if w.flash.shells > 0 and w.hold.eject then table.insert(out.effects, { w.flash.shell, at }) end
    for _, n in w.view.hands do
        if n ~= "" then table.insert(out.models, { n, at }) end
    end
    for k, v in w.sound do
        -- `impact` nennt eine Hälfte eines Paares, keinen Klang
        if type(v) == "string" and v ~= "" and k ~= "impact" then table.insert(out.sounds, { v, at }) end
    end
    for _, list in { w.sound.cues, w.sound.after } do
        for _, c in list do
            if type(c[1]) == "number" and type(c[2]) == "string" then
                table.insert(out.sounds, { c[2], at })
            else
                table.insert(out.wrong, `{at}: [sound] cues and after are lists of [time, "sound"]`)
            end
        end
    end
end

function M.all()
    local out = { wrong = {}, models = {}, sounds = {}, effects = {} }
    local function add(list)
        for _, t in list do
            table.insert(out.wrong, t)
        end
    end
    local arms, ability = require("skald/arms/desc"), require("skald/ability/desc")
    require("skald/ability")
    add(arms.check())
    add(ability.check())
    add(require("skald/match/desc").check())
    add(require("skald/shooter/ride/desc").check())
    -- Was sich lesen lässt, wird auf Modelle und Klänge durchgesehen
    for _, n in folder("weapons") do
        local ok, w = pcall(arms.load, n)
        if ok then weapon(w, `weapons/{n}.toml`, out) end
    end
    for _, n in folder("abilities") do
        local ok, a = pcall(ability.load, n)
        if ok then walk(a, `abilities/{n}.toml`, out) end
    end
    return out
end

return M
