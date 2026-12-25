local act = require("skald/act")
local signals = require("skald/signals")

local Offer = component({
    box = "",
    shop = "",
    craft = "",
    text = "",
    reach = slider(1.9, 0, 10, "m"),
})
Offer.help = {
    "Opens a chest, a shop or a workshop for whoever uses it",
    box = "Name of a [box] in bag.toml",
    shop = "Name of a file in shops/",
    craft = "Name of the place where something is made",
    text = "Text of the hint",
    reach = "How close a player has to be",
}
local TEXT = { box = "Open", shop = "Trade", craft = "Craft" }
local listening = false

function Offer:start()
    self.kind = if self.box ~= "" then "box" elseif self.shop ~= "" then "shop" else "craft"
    self.id = self[self.kind]
    if self.id == "" then error('offer needs box = "…", shop = "…" or craft = "…"', 0) end
    if self.kind == "shop" and not _story("shop", self.id) then
        error(`offer.shop: there is no file shops/{self.id}.toml`, 0)
    elseif self.kind == "box" and not _story("bag").box[self.id] then
        error(`offer.box: there is no [box.{self.id}] in bag.toml`, 0)
    end
    if not self.object:get("use") then
        local text = if self.text ~= "" then self.text else TEXT[self.kind]
        self.object:add("use", { text = text, reach = self.reach })
    end
    if listening then return end
    listening = true
    _objects.free(function()
        on("used", function(event)
            local offer = signals.part(event.who, "offer")
            if offer and offer.active then act.open(offer.kind, offer.id, event.by, event.who.pos) end
        end)
    end)
end

return Offer
