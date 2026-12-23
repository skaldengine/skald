-- Wissen aus codex/*.toml. Einträge entdeckt ein Skript mit learn("…") oder ihre Bedingung `unlock`.
local logic = require("skald/logic")
local X = {}
local ids = _story("codex")
local known = store.codex or {}
local waiting = {}
for _, id in ids do
    local d = _story("codex", id)
    if d.unlock and not known[id] then waiting[id] = d.unlock end
end

function X.learn(id)
    local d = _story("codex", id)
    if not d then error(`there is no codex/{id}.toml. Available: {table.concat(ids, ", ")}`, 2) end
    waiting[id] = nil
    if known[id] then return false end
    known[id] = { new = true }
    store.codex = known
    emit("codex", { id = id, title = tr("codex." .. id .. ".title", nil, d.title) })
    return true
end
function X.knows(id) return known[id] ~= nil end
function X.read(id)
    if known[id] and known[id].new then
        known[id].new = false
        store.codex = known
    end
end
-- Bekannte Einträge nach Gruppe: { id, title, text, group, picture, new }
function X.list()
    local out = {}
    for id, k in known do
        local d = _story("codex", id)
        if d then
            table.insert(out, {
                id = id,
                title = tr("codex." .. id .. ".title", nil, d.title),
                text = tr("codex." .. id .. ".text", nil, d.text),
                group = if d.group ~= "" then tr("codex." .. id .. ".group", nil, d.group) else "",
                picture = d.picture,
                order = d.order,
                new = k.new,
            })
        end
    end
    table.sort(out, function(a, b)
        if a.group ~= b.group then return a.group < b.group end
        return if a.order == b.order then a.title < b.title else a.order < b.order
    end)
    return out
end
logic.add("learn", X.learn)
logic.add("knows", X.knows)
local function look()
    for id, cond in table.clone(waiting) do
        if logic.check(cond, "codex/" .. id .. ".toml") then X.learn(id) end
    end
end
on("fact", look)
on("item", look)
on("quest", look)
on("talk_end", look)
-- Wer das Wissen erst später lädt, etwa das Tagebuch beim ersten Öffnen, findet auch, was bis dahin geschah
look()

return X
