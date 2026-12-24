-- Herstellen nach recipes.toml: craft.make("torch"), craft.list("forge"). Rezepte ohne `at` gehen überall.
-- Geheime Rezepte zeigt erst craft.learn("torch"), gemerkt in store._recipes. Seite dazu: skald/craft/page.
local logic = require("skald/logic")
local whose = require("skald/whose")
local bag = require("skald/bag")
local C = {}
local known = {}
local function recipe(id)
    if not known[id] then
        local d = _story("recipe", id)
            or error(`recipes.toml has no recipe '{id}'. Available: {table.concat(_story("recipe"), ", ")}`, 3)
        -- Ohne `gives` entsteht das, wonach das Rezept heißt
        if next(d.gives) == nil then d.gives[id] = 1 end
        known[id] = d
    end
    return known[id]
end
C.recipe = recipe
local learnt, set = whose.each("_recipes", function(saved) return saved or {} end)
C.state, C.set = learnt, set
-- An welcher Werkstatt der Spieler gerade steht, nil = an keiner. skald/goods und die Seite setzen es
C.at = {}

-- Das Ding, das man auf der Seite sieht
function C.first(id)
    local d = recipe(id)
    if d.gives[id] then return id end
    local all = {}
    for i in d.gives do
        table.insert(all, i)
    end
    table.sort(all)
    return all[1]
end
function C.knows(id) return not recipe(id).secret or learnt()[id] == true end
function C.learn(id)
    if C.knows(id) then return false end
    learnt()[id] = true
    learnt(true)
    emit("recipe", { id = id, item = C.first(id), whose = whose.now })
    return true
end
local function scaled(pile, n)
    local out = {}
    for id, k in pile do
        out[id] = k * n
    end
    return out
end
-- true, oder false und warum: "at", "when", "tools", "needs", "stack", "places", "weight"
function C.can(id, n, at)
    local d, p = recipe(id), bag.now()
    n = n or 1
    if d.at and (at or C.at[whose.now]) ~= d.at then return false, "at" end
    if not C.knows(id) or d.when and not logic.check(d.when, "recipes.toml, '" .. id .. "'") then
        return false, "when"
    end
    for _, tool in d.tools do
        if not p:has(tool) then return false, "tools" end
    end
    for item, k in d.needs do
        if not p:has(item, k * n) then return false, "needs" end
    end
    return p:fits(scaled(d.gives, n), scaled(d.needs, n))
end
-- So oft reicht, was man hat
function C.most(id)
    local d, p, n = recipe(id), bag.now(), 99
    for item, k in d.needs do
        n = math.min(n, math.floor(p:count(item) / k))
    end
    while n > 1 and not C.can(id, n) do
        n -= 1
    end
    return math.max(n, 0)
end
-- Warum es nicht geht, als Satz. Das Rezept darf mit `locked` selbst sagen, was fehlt
function C.reason(id, why)
    if why == "when" then
        return tr(`recipe.{id}.locked`, nil, if recipe(id).locked ~= "" then recipe(id).locked else "Not possible yet")
    end
    return require("skald/act").why(why)
end
function C.make(id, n)
    n = math.floor(n or 1)
    if n < 1 then return false end
    local ok, why = C.can(id, n)
    if not ok then return false, why end
    local d, p = recipe(id), bag.now()
    for item, k in d.needs do
        p:take(item, k * n)
    end
    for item, k in d.gives do
        p:give(item, k * n)
    end
    if d.run then logic.run(d.run, "recipes.toml, '" .. id .. "'") end
    emit("crafted", { id = id, count = n, item = C.first(id), whose = whose.now })
    return true
end
-- Was man hier herstellen kann: { id, name, item, group, secs, can, why }. Was überall geht, geht auch in der Werkstatt
function C.list(at)
    local out = {}
    for _, id in _story("recipe") do
        local d = recipe(id)
        if d.at and d.at ~= at or not C.knows(id) then continue end
        local item = C.first(id)
        local can, why = C.can(id, 1, at)
        table.insert(out, {
            id = id, name = bag.name(item), item = item, group = d.group, secs = d.secs, order = d.order,
            count = d.gives[item], can = can, why = why,
        })
    end
    table.sort(out, function(a, b)
        if a.group ~= b.group then return a.group < b.group end
        if a.order ~= b.order then return a.order < b.order end
        return a.name < b.name
    end)
    return out
end
logic.add("recipe", C.learn)

return C
