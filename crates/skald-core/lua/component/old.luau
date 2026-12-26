local TAKEN = { "start", "enable", "disable", "touched", "listen" }

local function begin(self)
    local class, own = self._.kind.class, {}
    for name in self._.kind.fields do
        own[name] = self[name]
    end
    self.e, self.o, self.name = self.object, own, self._.kind.name
    self.where = `{self.object.name}: {self.name}`
    self.home, self.yaw = self.home or self.object.pos, self.yaw or self.object.yaw
    for name, value in if class.new then _now.free(class.new, self.e, own, self) or {} else {} do
        self[name] = value
    end
    local state = self._state
    self._state = nil
    if state ~= nil and class.restore then self:restore(state) end
end

return function(old)
    if type(old) ~= "table" then error("old_part needs the table with the functions of the part", 0) end
    for _, name in TAKEN do
        if old[name] ~= nil then
            error(`the engine now calls a function '{name}' by itself. Give this function of the part another name`, 0)
        end
    end
    local made = table.clone(old)
    made._fields, made.start, made.help = old.keys or {}, begin, nil
    made.saves = { "_state", "home", "yaw" }
    return made
end
