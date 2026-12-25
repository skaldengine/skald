-- Zusammen spielen: `net.toml` sagt, was geteilt wird, dieser Baustein ist die Seite der Skripte dazu.
-- Beschreibung in docs/en/networking.md
local raw = _net()
local net = {}
local heard = {}
local walk = nil
local kept = {}
local found = nil

-- Ereignisse der Engine, alles andere ist eine Nachricht aus net.toml
local own = {
    join = true,
    leave = true,
    watch = true,
    unwatch = true,
    lost = true,
    back = true,
    player = true,
    state = true,
    field = true,
    closed = true,
    denied = true,
    takeover = true,
    room = true,
    answer = true,
}

-- ---------------- Was sich ein Skript zu einer Figur merkt, nach jeder der letzten Eingaben
local NOTES = 256
local PLAIN = { number = true, string = true, boolean = true, vector = true }

-- Zahlen, Texte und Vektoren von `from` nach `to`, dazu Tabellen aus solchen. `names`: nur diese Felder
local function copy(from, to, names, deep)
    -- Was es damals noch nicht gab
    if not names then
        for k, v in to do
            if PLAIN[type(v)] and from[k] == nil then to[k] = nil end
        end
    end
    local function one(k, v)
        if PLAIN[type(v)] then
            to[k] = v
        elseif deep and type(v) == "table" then
            local into = if type(to[k]) == "table" then to[k] else {}
            copy(v, into, nil, false)
            to[k] = into
        elseif v == nil then
            to[k] = nil
        end
    end
    if names then
        for _, k in names do
            one(k, from[k])
        end
        return
    end
    for k, v in from do
        one(k, v)
    end
end
local function note(k, n)
    local at = k.at[n % NOTES + 1] or { of = {} }
    at.n, k.last = n, n
    copy(k.of, at.of, k.names, true)
    k.at[n % NOTES + 1] = at
end
local function recall(k, n)
    local at = k.at[n % NOTES + 1]
    if at and at.n == n then copy(at.of, k.of, k.names, true) end
end

raw:hook(function(name, ...)
    if name == "games" then
        if found then go(found, ...) end
        return
    end
    local list = heard[name]
    if not list then return end
    for _, f in table.clone(list) do
        -- Einer davor kann ihn abgemeldet haben
        if table.find(list, f) then go(f, ...) end
    end
end, function(e, p, dt)
    if not walk then return end
    local k = not raw.server and kept[e]
    if not k then return walk(e, p.input, dt, p) end
    -- Bei einer Wiederholung zählt, was er sich nach der Eingabe davor gemerkt hatte
    local n = p.input.n
    if raw.again and n <= k.last then recall(k, n - 1) end
    walk(e, p.input, dt, p)
    note(k, n)
end)

function net.on(name, f)
    if not own[name] then raw:knows(name) end
    heard[name] = heard[name] or {}
    table.insert(heard[name], f)
    return function()
        local i = table.find(heard[name], f)
        if i then table.remove(heard[name], i) end
    end
end

function net.move(f)
    walk = f
    raw:moves(f ~= nil)
end
-- Was sich das Skript zu dieser Figur merkt, in einer Tabelle: Wird sie berichtigt, gilt wieder, was darin stand.
-- Ein Held aus dem Paket platformer oder skald/topdown nennt in `kept` selbst, was davon zählt
function net.keep(e, t)
    -- Von Figuren, die es nicht mehr gibt, muss sich niemand etwas merken
    for old in kept do
        if not old.alive then kept[old] = nil end
    end
    kept[e] = { of = t, names = t.kept, at = {}, last = -1 }
    return t
end
function net.send(name, ...) raw:send(name, ...) end
-- Von einem anderen vor diesem Bildschirm als dem ersten
function net.send_as(p, name, ...) raw:send_as(p, name, ...) end
-- `p`: ein Spieler oder eine Liste
function net.send_to(p, name, ...) raw:send_to(p, name, ...) end
function net.send_near(pos, metres, name, ...) raw:send_near(pos, metres, name, ...) end
function net.player(e) return raw:player(e) end
function net.rewind(p, f) return raw:rewind(p, f) end
-- Für Dinge mit `sight = true`: Wer es hört, erfährt eine Weile auch durch Wände, wo es ist. `whom`: Meter oder Spieler
function net.reveal(e, secs, whom) raw:reveal(e, secs or 1, whom) end
-- Alle, die gerade erfahren, wo es ist
function net.known_to(e) return raw:known_to(e) end
-- Erfährt `p` gerade, wo es ist?
function net.knows(p, e) return raw:knows_of(p, e) end
-- Dinge mit `sight` sieht niemand weiter als so viele Meter. Ohne Zahl: so weit der Blick reicht
function net.see(metres) raw:see(metres) end
function net.ray(from, dir, metres, without) return raw:ray(from, dir, metres, without) end
-- Solange an, geht das Mikrofon dieses Spielers hinaus, wenn er eines erlaubt hat
function net.talk(on) raw:talk(on and true or false) end
function net.voice_to(who) raw:voice_to(who) end
-- `p`: auf dem Server, was dieser Mitspieler kostet und was von ihm abgewiesen wurde
function net.stats(p) return raw:stats(p) end

-- `ban`: Sekunden, in denen von dieser Adresse niemand mehr hereinkommt
function net.kick(p, why, o) raw:kick(p, why, o and o.ban) end
function net.pardon() raw:pardon() end
-- Eine Zeile wie "kick Bob" an den Server, "help" nennt alle. Die Antwort kommt als Ereignis "answer"
function net.command(text) raw:command(text) end
function net.add_bot(name) return raw:bot(name) end
function net.host(o) raw:host(o) end
function net.describe(o) raw:describe(o) end
function net.join(address, o) raw:join(address, o) end
function net.leave() raw:leave() end
-- Der n-te vor diesem Bildschirm, 1 ist der, der immer da ist. Mit `o` nimmt er Platz: { device, view, name, token }.
-- Zurück kommt der Mitspieler, sobald er einer ist
function net.person(n, o) return raw:person(n, o) end
function net.person_leaves(n) raw:person_leaves(n) end
function net.hands() return raw:hands() end
function net.invite() return raw:invite() end

-- Ohne Funktion hört die Suche auf
function net.find(f)
    found = f
    raw:find(f ~= nil)
end

-- f() nach so vielen Sekunden Spielzeit. Anders als wait() auch mit `rollback` erlaubt: Hier wartet nur eine Liste
local later = {}

on_tick(function(dt)
    if #later == 0 then return end
    local due = {}
    for i = #later, 1, -1 do
        local e = later[i]
        e.left -= dt
        if e.left <= 1e-5 then
            table.remove(later, i)
            table.insert(due, 1, e)
        end
    end
    for _, e in due do
        if not e.off then go(e.f) end
    end
end, -1)

-- Zurück kommt eine Funktion, die es absagt
function net.after(seconds, f)
    local e = { left = seconds, f = f }
    table.insert(later, e)
    return function()
        e.off = true
        local i = table.find(later, e)
        if i then table.remove(later, i) end
    end
end

return setmetatable(net, {
    __index = function(_, k) return raw[k] end,
    __newindex = function(_, k) error("net." .. tostring(k) .. " cannot be set", 2) end,
})
