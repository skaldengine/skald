-- Gemeinsamer Stand der Gespräche: geladene Dateien, Sprecher, Gedächtnis und Verlauf.
local logic = require("skald/logic")
local D = {
    active = false,
    now = nil, -- laufendes Gespräch
    -- Zeigt die Zeilen, nil = skald/subtitles: show(zeile), clear(zeile), wenn es mag auch rush(zeile) und ask(an)
    display = nil,
    history = {}, -- { who, name, text, choice }
    memory = store._talks or { seen = {}, picked = {}, turn = {} },
    options = {
        auto = true, -- weiter, sobald die Zeile vorbei ist. Sonst wartet jede auf einen Tastendruck
        camera = true,
        next = { "use", "jump", "attack" },
        skip = "skip", -- gedrückt halten spult bis zur nächsten Antwort vor
    },
}
local talks, casts = {}, {}

function D.talk_of(file)
    talks[file] = talks[file] or _story("talk", file)
    if not talks[file] then
        error(`there is no dialogue/{file}.talk. Available: {table.concat(_story("talk"), ", ")}`, 0)
    end
    return talks[file]
end
function D.cast_of(who)
    if casts[who] == nil then casts[who] = _story("cast", who) or false end
    return casts[who] or nil
end
function D.name(who)
    local c = D.cast_of(who)
    return if c and c.name ~= "" then tr("cast." .. who, nil, c.name) else ""
end
function D.thing(who)
    if who == "" then return nil end
    local c = D.cast_of(who)
    return world:find(c and c.entity or who)
end
function D.node_of(talk, node)
    local pc = talk.nodes[node]
    if not pc then error(`dialogue/{talk.name}.talk has no node '{node}'`, 0) end
    return pc
end
function D.remember() store._talks = D.memory end
function D.note(entry)
    table.insert(D.history, entry)
    if #D.history > 200 then table.remove(D.history, 1) end
end

-- Bedingungen: seen("camp/gate") oder seen("gate") im selben Gespräch, visits(…) zählt
function D.visits(node)
    if not string.find(node, "/", 1, true) and D.now then node = D.now.file .. "/" .. node end
    return D.memory.seen[node] or 0
end
logic.add("visits", D.visits)
logic.add("seen", function(node) return D.visits(node) > 0 end)

function D.hero()
    for _, who in _story("cast") do
        if D.cast_of(who).player then return who end
    end
    return "hero"
end

return D
