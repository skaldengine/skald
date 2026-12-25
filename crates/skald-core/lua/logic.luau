-- Bedingungen und Anweisungen aus Textdateien (Gespräche, Aufgaben, Wissen). Sie sehen alle Tatsachen aus facts.toml
-- als einfache Namen, dazu has(), give(), quest(), seen() … und alles, was Skripte mit logic.add anmelden.
local L = {}
local extra, code = {}, {}
local homes, soft = nil, {}

local function learn()
    if homes then return end
    local all, by, gentle = {}, {}, {}
    for _, from in _words() do
        local own = require(from)
        if type(own) ~= "table" or type(own.words) ~= "table" then
            error(`{from}.luau has to return a table with words = \{ … }, see packages.md`, 0)
        end
        for word, module in own.words do
            local other = by[word]
            if other and not other:find("^skald/") then
                error(`{other}.luau and {from}.luau both bring the word '{word}'. Use only one of these packages`, 0)
            end
            if other and not from:find("^skald/") then _replaces("words", word, from:match("^[^/]+")) end
            all[word], by[word], gentle[word] = module, from, nil
        end
        for _, word in own.soft or {} do
            gentle[word] = true
        end
    end
    homes, soft = all, gentle
end

function L.add(name, f) extra[name] = f end
function L.wake(name)
    learn()
    if homes[name] then require(homes[name]) end
end

local env = setmetatable({}, {
    __index = function(_, k)
        learn()
        local v = extra[k]
        if v ~= nil and not (soft[k] and facts:has(k)) then return v end
        if facts:has(k) then return facts[k] end
        if homes[k] then
            require(homes[k])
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
function L.knows(name)
    learn()
    return extra[name] ~= nil or homes[name] ~= nil or _G[name] ~= nil
end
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
