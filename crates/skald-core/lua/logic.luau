-- Bedingungen und Anweisungen aus Textdateien (Gespräche, Aufgaben, Wissen). Sie sehen alle Tatsachen aus facts.toml
-- als einfache Namen, dazu has(), give(), quest(), seen() … und alles, was Skripte mit logic.add anmelden.
local L = {}
local extra, code = {}, {}
-- Namen, die ein Baustein mitbringt. Er wird erst geladen, wenn ein Text ihn braucht
local HOME = {
    has = "skald/bag",
    count = "skald/bag",
    give = "skald/bag",
    take = "skald/bag",
    worn = "skald/bag",
    quest = "skald/quests",
    begin = "skald/quests",
    step = "skald/quests",
    done = "skald/quests",
    fail_quest = "skald/quests",
    seen = "skald/dialogue",
    visits = "skald/dialogue",
    learn = "skald/codex",
    knows = "skald/codex",
    skill = "skald/skills",
    points = "skald/skills",
    opinion = "skald/ai/memory/words",
    standing = "skald/ai/memory/words",
    wanted = "skald/ai/memory/words",
    fine_of = "skald/ai/memory/words",
    settle = "skald/ai/memory/words",
    level = "skald/level",
    xp = "skald/level",
    recipe = "skald/craft",
    status = "skald/status",
    cure = "skald/status",
    suffers = "skald/status",
    discover = "skald/map",
    discovered = "skald/map",
    hint = "skald/hints",
    knows_hint = "skald/hints",
    feat = "skald/feats",
    has_feat = "skald/feats",
}

-- Wörter, die ein Spiel schon selbst als Tatsache haben kann. Seine gilt dann
local SOFT = { level = true, xp = true, recipe = true, status = true, cure = true, hint = true, feat = true }

function L.add(name, f) extra[name] = f end
function L.wake(name)
    if HOME[name] then require(HOME[name]) end
end

local env = setmetatable({}, {
    __index = function(_, k)
        local v = extra[k]
        if v ~= nil and not (SOFT[k] and facts:has(k)) then return v end
        if facts:has(k) then return facts[k] end
        if HOME[k] then
            require(HOME[k])
            return extra[k]
        end
        v = _G[k]
        if v == nil then
            error("'" .. tostring(k) .. "' is neither a fact in facts.toml nor a function for conditions", 0)
        end
        return v
    end,
    __newindex = function(_, k, v) facts[k] = v end,
})
local function get(text, where)
    local f = code[text]
    if not f then
        f = _compile(text, where or "condition", env)
        code[text] = f
    end
    return f
end
-- Für `skald check`: gibt es diesen Namen auch ohne Tatsache?
function L.knows(name) return extra[name] ~= nil or HOME[name] ~= nil or _G[name] ~= nil end
-- Wert eines Ausdrucks
function L.value(text, where) return get(text, where)() end
function L.check(text, where) return not not get(text, where)() end
function L.run(text, where) get(text, where)() end
-- Wert für einen Platzhalter im Text: {wood}, {mara.trust}
function L.lookup(name)
    local ok, v = pcall(get, name, "text")
    if not ok then return nil end
    ok, v = pcall(v)
    if not ok or type(v) == "function" or type(v) == "userdata" then return nil end
    return v
end

return L
