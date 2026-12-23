-- Möglichkeiten, aus denen die fertigen Figuren bestehen. Jede ist eine Tabelle { name, want, run } und lässt sich auch
-- einzeln in eigene Figuren einbauen.
local M = table.clone(require("skald/ai/duty"))
for k, v in require("skald/ai/fight") do
    M[k] = v
end
return M
