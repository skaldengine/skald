-- Waffen lesen: `weapons/<name>.toml` mit allen Vorgaben, geprüft. Eine Datei nennt nur, was anders ist.
local M = { sheets = {}, dir = "weapons" }

-- Vorgaben. NONE: Der Schlüssel darf fehlen und hat keine Vorgabe
local NONE = {}
local ANY = {}
local HEAD = {
    title = "", slot = 1, kind = "ray", mode = "auto", burst = 3, rate = 600, damage = 20, pellets = 1, range = 120,
    falloff = {}, zones = ANY, pierce = 0, bodies = 1, armour = 0.5, push = 0, force = -1, magazine = 30, reserve = 90,
    cost = 1, equip = 0.5, speed = 1, noise = 40, icon = "", note = "",
}
local PARTS = {
    spread = {
        hip = 2, aim = 0.2, move = 1.5, run = 0, air = 5, land = 0, crouch = 0.7, shot = 0.3, most = 4, settle = 8,
        pattern = {},
    },
    recoil = {
        pattern = { { 0, 0.5 } }, again = 1, random = 0.1, aim = 0.8, crouch = 0.85, rise = 0.03, back = 9,
        rest = 0.25, shake = 0,
    },
    reload = { secs = 2, empty = 0, at = 0.7, each = false, auto = true },
    aim = { secs = 0.2, zoom = 1.25, speed = 0.6, scope = false },
    shot = {
        speed = 40, gravity = 9.8, drag = 0, model = "", scale = 1, radius = 0.05, fuse = 0, bounce = 0, blast = NONE,
        effect = NONE, spin = 0,
    },
    blade = { reach = 1.9, arc = 70, at = 0.12, back = 1, clips = {} },
    hold = {
        model = "", grip = { 0, 0, 0 }, tilt = 16, rot = NONE, scale = 1, left = NONE, muzzle = { 0, 0, -0.5 },
        eject = NONE, pose = "rifle",
    },
    view = {
        model = "", hands = {}, pos = { 0.07, -0.13, -0.32 }, rot = { 0, 0, 0 }, aim = { 0, -0.06, -0.24 },
        aim_rot = { 0, 0, 0 }, fov = 50, weight = 1, kick = { 0, 0.01, 0.05 }, parts = ANY, reload = {}, blow = {},
        muzzle = NONE, draw = NONE,
    },
    sound = {
        fire = "", far = "", blend = { 35, 60 }, tail = "", room = "", empty = "", reload = "", equip = "", hit = "",
        impact = "bullet", glance = "", pass = "", shell = "", cues = {}, after = {},
    },
    flash = { size = 1, light = 1, smoke = 1, shells = 1, shell = "casing", shell_at = 0, tracer = 1, model = "" },
}
local BLAST = { radius = 4, damage = 90, edge = 0.2, push = 6, own = 0.5, power = -1, crater = 0 }
local CHOICE = {
    kind = { "ray", "shot", "blade", "none" },
    mode = { "auto", "single", "burst" },
}
M.zones = { head = 2, arm = 0.85, leg = 0.85 }

local function names(t)
    local out = {}
    for k in t do
        table.insert(out, k)
    end
    table.sort(out)
    return table.concat(out, ", ")
end

-- Gewöhnliche Tabellen: was aus einer Datei kommt, ist für `table.clone` gesperrt
local function plain(v)
    if type(v) ~= "table" then return v end
    local out = {}
    for k, x in v do
        out[k] = plain(x)
    end
    return out
end
-- Werte aus `t` über die Vorgaben legen. `bad(text)` sammelt Fehler, `choice` nennt erlaubte Worte
local function fill(t, defaults, at, bad, choice)
    local out = {}
    for k, d in defaults do
        if d ~= NONE and d ~= ANY then out[k] = if type(d) == "table" then table.clone(d) else d end
    end
    for k, v in t do
        local d = defaults[k]
        if d == nil then
            bad(`{at}: unknown key '{k}'. Known: {names(defaults)}`)
        elseif d ~= NONE and d ~= ANY and type(v) ~= type(d) then
            bad(`{at}: '{k}' has to be a {type(d)}, not a {type(v)}`)
        elseif choice and choice[k] and not table.find(choice[k], v) then
            bad(`{at}: {k} = "{v}" does not exist. Allowed: {table.concat(choice[k], ", ")}`)
        else
            out[k] = plain(v)
        end
    end
    return out
end
M.fill = fill

-- Eine Tabelle zu einer Waffe machen
function M.make(name, raw, bad)
    local at = `{M.dir}/{name}.toml`
    local head = {}
    for k, v in raw do
        if not PARTS[k] then head[k] = v end
    end
    local w = fill(head, HEAD, at, bad, CHOICE)
    w.name = name
    if w.title == "" then w.title = name end
    for part, defaults in PARTS do
        w[part] = fill(raw[part] or {}, defaults, `{at}: [{part}]`, bad)
    end
    local z = table.clone(M.zones)
    for k, v in w.zones or {} do
        z[k] = v
    end
    w.zones = z
    -- Ohne jede Zeit würde nie geladen: Das Magazin füllt sich auf dem Weg
    w.reload.secs = math.max(w.reload.secs, 0.01)
    if w.reload.empty <= 0 then w.reload.empty = w.reload.secs end
    if w.shot.blast then w.shot.blast = fill(w.shot.blast, BLAST, `{at}: [shot] blast`, bad) end
    -- Ein Geschoss aus einer Pistole hat etwa 3 Ns
    if w.force < 0 then w.force = w.damage * 0.12 end
    if w.view.model == "" then w.view.model = w.hold.model end
    if w.kind == "blade" or w.kind == "none" then w.magazine, w.reserve = 0, 0 end
    if w.rate <= 0 then
        bad(`{at}: rate has to be more than 0`)
        w.rate = 600
    end
    for part, what in { spread = "places [x, y]", recoil = "kicks [right, up]" } do
        for _, p in w[part].pattern do
            if type(p) ~= "table" or #p ~= 2 or type(p[1]) ~= "number" or type(p[2]) ~= "number" then
                bad(`{at}: [{part}] pattern needs {what}, two numbers each`)
                w[part].pattern = {}
                break
            end
        end
    end
    if #w.recoil.pattern == 0 then w.recoil.pattern = { { 0, 0 } } end
    local near = w.sound.blend
    if #near ~= 2 or type(near[1]) ~= "number" or type(near[2]) ~= "number" or near[2] <= near[1] then
        bad(`{at}: [sound] blend needs two growing distances in metres, for example [35, 60]`)
        w.sound.blend = { 35, 60 }
    end
    for i, f in w.falloff do
        if type(f) ~= "table" or #f ~= 2 or (i > 1 and f[1] <= w.falloff[i - 1][1]) then
            bad(`{at}: falloff needs pairs [metres, factor] with growing distance`)
            w.falloff = {}
            break
        end
    end
    return w
end

function M.load(name)
    if M.sheets[name] then return M.sheets[name] end
    local wrong = {}
    local w = M.make(name, data(`{M.dir}/{name}`), function(t) table.insert(wrong, t) end)
    if #wrong > 0 then error(table.concat(wrong, "\n"), 0) end
    M.sheets[name] = w
    return w
end
-- Eine Waffe ohne Datei anmelden oder Werte ändern: `skald balance --weapon smg.damage=19`
function M.define(name, raw)
    M.sheets[name] = M.make(name, raw, function(t) error(t, 0) end)
    return M.sheets[name]
end
function M.all() return folder(M.dir) end

function M.check()
    local wrong = {}
    for _, n in M.all() do
        local ok, e = pcall(function()
            M.make(n, data(`{M.dir}/{n}`), function(t) table.insert(wrong, t) end)
        end)
        if not ok then table.insert(wrong, tostring(e)) end
    end
    return wrong
end

return M
