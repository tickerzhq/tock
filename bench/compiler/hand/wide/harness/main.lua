-- main <in.txt> <repeats> <untimed repeats>, writes rows.txt and ns.txt. Making the inputs is not timed.
local ffi = require("ffi")
local solve = require("prog")
ffi.cdef("typedef struct { long s, ns; } moment; int clock_gettime(int, moment *);")
local moment = ffi.new("moment")
local function now()
  ffi.C.clock_gettime(1, moment)
  return tonumber(moment.s) * 1e9 + tonumber(moment.ns)
end

local whole, at
local out = {}
local function text()
  local stop = whole:find("\n", at, true)
  local s = whole:sub(at, stop - 1)
  at = stop + 1
  return s
end
local function num() return tonumber(text()) end
local function list(one)
  local v = {}
  for i = 1, num() do v[i] = one() end
  return v
end
local function dict(one)
  local m = {}
  for _ = 1, num() do
    local k = text()
    m[k] = one()
  end
  return m
end
local function put(x) out[#out + 1] = type(x) == "number" and ("%d"):format(x) or x end
--GLUE
local function all()
  at = 1
  return list(read_in)
end
local function save(path)
  out[#out + 1] = ""
  local f = io.open(path, "wb")
  f:write(table.concat(out, "\n"))
  f:close()
  out = {}
end

local f = io.open(arg[1], "rb")
whole = f:read("*a")
f:close()
local reps, warm = tonumber(arg[2]), tonumber(arg[3])
local raw = all()
put(#raw)
for _, x in ipairs(raw) do write_out(solve(x)) end
save("rows.txt")
local ns = 0
for k = 1, reps + warm do
  local xs = all()
  collectgarbage() -- what making the inputs left behind is not the program's to clean up
  local t = now()
  for i = 1, #xs do solve(xs[i]) end
  if k > warm then ns = ns + now() - t end
end
put(ns)
save("ns.txt")
