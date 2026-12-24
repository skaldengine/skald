-- Öffnet jemandem, der es benutzt, eine Truhe, einen Händler oder eine Werkstatt: box = "cellar", shop = "mara" oder
-- craft = "forge". Bringt `use` selbst mit, wenn das Ding keines hat.
local P = require("skald/parts")
local act = require("skald/act")
local listening = false
local Offer = { keys = { box = "", shop = "", craft = "", text = "", reach = 1.9 } }

function Offer.new(e, o)
    local kind = if o.box ~= "" then "box" elseif o.shop ~= "" then "shop" else "craft"
    local id = o[kind]
    if id == "" then error(`'{e.name}': the part "offer" needs box = "…", shop = "…" or craft = "…"`, 0) end
    local known = if kind == "shop" then _story("shop", id) elseif kind == "box" then _story("bag").box[id] else true
    if not known then
        error(`'{e.name}': there is no {if kind == "shop" then `shops/{id}.toml` else `[box.{id}] in bag.toml`}`, 0)
    end
    local text = o.text
    if text == "" then text = if kind == "box" then "Open" elseif kind == "shop" then "Trade" else "Craft" end
    if not listening then
        listening = true
        on("used", function(ev)
            local p = P.of(ev.who, "offer")
            if p then act.open(p.kind, p.id, ev.by, ev.who.pos) end
        end)
    end
    -- Ein eigenes `use` am selben Ding kommt nach diesem hier und geht vor
    if not P.of(e, "use") then P.add(e, "use", { text = text, reach = o.reach }) end
    return { kind = kind, id = id }
end

return Offer
