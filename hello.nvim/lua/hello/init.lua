local rust = require("hello_rust")

local M = {}

M.setup = rust.setup
M.greet = rust.greet

return M
