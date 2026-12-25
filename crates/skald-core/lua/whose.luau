-- Wessen Tasche, Fähigkeiten und Rezepte gerade gemeint sind. Allein ist es immer der eine, der "" heißt und dessen
-- Stand direkt in `store` liegt. Im Netz führt der Server jeden Mitspieler unter einem eigenen Namen, siehe
-- skald/goods: whose.as("p:Mara", bag.give, "wood") gibt ihr das Holz. Truhen haben auf dieselbe Art eine Tasche.
local W = { now = "" }

function W.get(key, name)
    if name == "" then return store[key] end
    local all = store._others
    return all and all[name] and all[name][key]
end
function W.put(key, name, v)
    if name == "" then
        store[key] = v
        return
    end
    local all = store._others or {}
    local one = all[name] or {}
    one[key] = v
    all[name] = one
    store._others = all
end
-- f(…) läuft für diesen Namen
function W.as(name, f, ...)
    local was = W.now
    W.now = name
    local out = table.pack(pcall(f, ...))
    W.now = was
    if not out[1] then error(out[2], 0) end
    return table.unpack(out, 2, out.n)
end
-- Zu wem gehört diese Figur? skald/goods setzt eine andere Antwort ein
function W.of(_e) return "" end
function W.shared() return false end
-- Und umgekehrt: die Figur, an der ein Trank wirkt
function W.figure(_name)
    local p = require("skald/who").all()[1]
    return p and p.e
end

-- Ein Stand je Name, gelesen beim ersten Mal: local mine = whose.each("skills", function(saved) return saved or {} end)
-- mine() ist der jetzige, mine(true) schreibt ihn zurück
function W.each(key, make)
    local all = {}
    return function(write, name)
        name = name or W.now
        if not all[name] then all[name] = make(W.get(key, name)) end
        if write then W.put(key, name, all[name]) end
        return all[name]
    end, function(name, v)
        all[name] = v
        W.put(key, name, v)
    end
end

return W
